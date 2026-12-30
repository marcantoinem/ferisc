//! Statements in general.

use super::assignment_lowerer::AssignmentLowerer;
use super::call_lowerer::CallLowerer;
use super::editor_hinter::EditorHinter;
use super::for_lowerer::ForLowerer;
use super::frame::{Frame, FrameKind};
use super::if_lowerer::IfLowerer;
use super::jump::Jump;
use super::loop_lowerer::LoopLowerer;
use super::match_lowerer::MatchLowerer;
use super::modifiers::Modifiers;
use super::statement_attributes::StatementAttributes;
use super::while_lowerer::WhileLowerer;
use crate::vocabulary::{ExprView, SourceTokens, Word};
use proc_macro2::{Span, TokenStream};
use quote::{ToTokens, quote};
use syn::spanned::Spanned;
use syn::visit::Visit;
use syn::{Block, Error, Expr, ExprBlock, Ident, Label, LitStr, Local, Pat, PatIdent, Stmt};

/// Compiles the body of one function.
pub struct BodyCompiler {
    /// The `ferisc::Builder` in the generated code.
    builder: Ident,
    /// Target of `return`: the end of the function.
    exit: Ident,
    /// Loops and labeled blocks around the statement being compiled, the
    /// innermost last. Arrival Usage.
    frames: Vec<Frame>,
    label_count: usize,
}

impl BodyCompiler {
    /// The name of the builder in the generated code.
    pub fn builder_ident() -> Ident {
        Ident::new("__ferisc_b", Span::mixed_site())
    }

    /// Compiles a function body. `top_level` lets a final `loop` use the
    /// hardware wrap.
    ///
    /// A statement that does not compile becomes its error, and the others
    /// are compiled all the same: the function keeps its signature for its
    /// callers, every error is reported at once, and an editor keeps
    /// documenting and completing the rest of the body while a line is being
    /// typed.
    pub fn compile(stmts: &[Stmt], top_level: bool) -> TokenStream {
        let mut compiler = BodyCompiler {
            builder: Self::builder_ident(),
            exit: Ident::new("__ferisc_exit", Span::mixed_site()),
            frames: Vec::new(),
            label_count: 0,
        };
        let code = match top_level {
            true => compiler.compile_top_level(stmts),
            false => compiler.compile_stmts(stmts),
        };
        let (builder, exit) = (&compiler.builder, &compiler.exit);
        let hints = EditorHinter::hint_names(stmts);
        // The hints come last: an editor looks for the call around an
        // argument in the first place the argument appears.
        quote! {
            let #exit = #builder.label();
            #code
            #builder.bind(#exit);
            #[allow(clippy::let_underscore_untyped)]
            { #hints }
        }
    }

    pub fn builder(&self) -> &Ident {
        &self.builder
    }

    /// Compiles `stmts` in the scope of the caller.
    pub fn compile_stmts(&mut self, stmts: &[Stmt]) -> TokenStream {
        stmts
            .iter()
            .map(|stmt| self.compile_stmt(stmt, false))
            .collect()
    }

    pub fn compile_block(&mut self, block: &Block) -> TokenStream {
        self.compile_scope(&block.stmts)
    }

    /// Compiles `stmts` in a scope of their own.
    pub fn compile_scope(&mut self, stmts: &[Stmt]) -> TokenStream {
        let code = self.compile_stmts(stmts);
        quote!({ #code })
    }

    /// Compiles the statements of a loop or of a labeled block.
    pub fn compile_frame(&mut self, frame: Frame, stmts: &[Stmt]) -> TokenStream {
        self.frames.push(frame);
        let code = self.compile_scope(stmts);
        self.frames.pop();
        code
    }

    /// A name for a label that no other has.
    pub fn next_label(&mut self) -> Ident {
        self.label_count += 1;
        let name = format!("__ferisc_l{}", self.label_count);
        Ident::new(&name, Span::mixed_site())
    }

    /// Names the statement `node` for the errors of what follows.
    pub fn at(&self, node: impl ToTokens) -> TokenStream {
        let span = node.to_token_stream().span();
        self.at_span(node, span)
    }

    /// `at` for a statement whose text starts with a keyword the macro
    /// wrote: `span` is where the statement is in the source, for errors
    /// found at compile time.
    pub fn at_span(&self, node: impl ToTokens, span: Span) -> TokenStream {
        let builder = &self.builder;
        let text = LitStr::new(&SourceTokens::from_node(node).to_text(), span);
        quote!(#builder.at(#text);)
    }

    /// Exports the name of a loop, if it has one, for listings.
    pub fn loop_name(&self, label: Option<&Label>, top: &Ident) -> Option<TokenStream> {
        let builder = &self.builder;
        let name = label?.name.ident.to_string();
        Some(quote!(#builder.name(#top, #name);))
    }

    /// Where `jump`, which is the statement `at`, goes.
    pub fn jump_target(&self, jump: Jump, at: &Expr) -> syn::Result<Ident> {
        match jump {
            Jump::Break(label) => self
                .frame_named(label)
                .ok_or_else(|| Error::new_spanned(at, "`break` outside of a loop"))?
                .break_target(at),
            Jump::Continue(label) => self
                .frame_named(label)
                .ok_or_else(|| Error::new_spanned(at, "`continue` outside of a loop"))?
                .continue_target(at),
            Jump::Return => Ok(self.exit.clone()),
        }
    }
}

impl BodyCompiler {
    /// The last statement may use the hardware wrap.
    fn compile_top_level(&mut self, stmts: &[Stmt]) -> TokenStream {
        let Some((last, stmts)) = stmts.split_last() else {
            return TokenStream::new();
        };
        let mut code = self.compile_stmts(stmts);
        code.extend(self.compile_stmt(last, true));
        code
    }

    fn compile_stmt(&mut self, stmt: &Stmt, last: bool) -> TokenStream {
        let hint = match stmt {
            Stmt::Expr(expr, _) => EditorHinter::hint_call(expr),
            _ => TokenStream::new(),
        };
        let code = self
            .lower_stmt(stmt, last)
            .unwrap_or_else(Error::into_compile_error);
        quote!(#hint #code)
    }

    fn lower_stmt(&mut self, stmt: &Stmt, last: bool) -> syn::Result<TokenStream> {
        match stmt {
            Stmt::Local(local) => lower_local(local),
            Stmt::Item(item) => Ok(item.to_token_stream()),
            Stmt::Macro(mac) => Ok(mac.to_token_stream()),
            Stmt::Expr(expr, _) => self.lower_statement(expr, last),
        }
    }

    fn lower_statement(&mut self, expr: &Expr, last: bool) -> syn::Result<TokenStream> {
        let (attributes, expr) = StatementAttributes::from_expr(expr.clone());
        let modifiers = Modifiers::from_attributes(&attributes.attrs)?;
        self.lower_expr(&expr, modifiers, last)
    }

    fn lower_expr(
        &mut self,
        expr: &Expr,
        modifiers: Modifiers,
        last: bool,
    ) -> syn::Result<TokenStream> {
        match expr {
            Expr::Loop(node) => Ok(LoopLowerer::new(self).lower(node, &modifiers, last)),
            Expr::While(node) => WhileLowerer::new(self).lower(node, modifiers),
            Expr::ForLoop(node) => ForLowerer::new(self).lower(node, &modifiers),
            Expr::Assign(node) => AssignmentLowerer::new(self).lower(node, expr, &modifiers),
            Expr::Break(_) | Expr::Continue(_) | Expr::Return(_) => {
                self.lower_jump(expr, &modifiers)
            }
            Expr::Call(_) | Expr::MethodCall(_) | Expr::Paren(_) => {
                self.lower_chain(expr, modifiers)
            }
            _ => self.lower_unmodified(expr, &modifiers),
        }
    }

    /// The statements that take neither side-set nor delay.
    fn lower_unmodified(&mut self, expr: &Expr, modifiers: &Modifiers) -> syn::Result<TokenStream> {
        let what = match expr {
            Expr::If(_) => "an `if`; put `.side(n)` or `.delay(n)` on its condition",
            Expr::Match(_) => "a `match`",
            Expr::Block(_) => "a block",
            Expr::Macro(_) => "a Rust macro",
            // `pull().noblo` while typing: for an editor to complete.
            Expr::Field(field) if ExprView::new(&field.base).is_builtin_chain() => {
                let member = &field.member;
                return Ok(step_member(quote!(#member)));
            }
            _ => return Err(not_a_statement(expr)),
        };
        if !modifiers.is_empty() {
            return Err(Error::new_spanned(
                expr,
                format!("`side` and `delay` do not apply to {what}"),
            ));
        }
        match expr {
            Expr::If(node) => IfLowerer::new(self).lower(node),
            Expr::Match(node) => MatchLowerer::new(self).lower(node),
            Expr::Block(node) => Ok(self.lower_block(node)),
            other => Ok(quote!(#other;)),
        }
    }

    fn lower_block(&mut self, node: &ExprBlock) -> TokenStream {
        let Some(label) = &node.label else {
            return self.compile_block(&node.block);
        };
        let end = self.next_label();
        let kind = FrameKind::Block { end: end.clone() };
        let code = self.compile_frame(Frame::from_label(Some(label), kind), &node.block.stmts);
        let builder = &self.builder;
        quote! { let #end = #builder.label(); #code #builder.bind(#end); }
    }

    fn lower_jump(&self, expr: &Expr, modifiers: &Modifiers) -> syn::Result<TokenStream> {
        let Some(jump) = Jump::from_expr(expr)? else {
            return Err(not_a_statement(expr));
        };
        let target = self.jump_target(jump, expr)?;
        let (builder, at, chain) = (&self.builder, self.at(expr), modifiers.to_chain());
        Ok(quote! { #at #builder.jmp(::ferisc::isa::Cond::Always, #target) #chain; })
    }

    /// An instruction with its methods, `pull().noblock().delay(1)`.
    fn lower_chain(&mut self, expr: &Expr, mut modifiers: Modifiers) -> syn::Result<TokenStream> {
        let mut base = modifiers.strip(expr)?;
        while let Expr::Paren(paren) = base {
            base = modifiers.strip(&paren.expr)?;
        }
        match base {
            Expr::Call(call) => CallLowerer::new(self, call, expr).lower(&modifiers),
            Expr::Assign(_) => self.lower_expr(base, modifiers, false),
            // `pull().something`: let Rust report the unknown method on
            // `Step`, which also lets an editor complete it.
            Expr::MethodCall(call) if ExprView::new(&call.receiver).is_builtin_chain() => {
                let method = &call.method;
                Ok(step_member(quote!(#method())))
            }
            _ => Err(not_a_statement(expr)),
        }
    }

    /// The innermost frame that a jump with this label, or none, is about.
    fn frame_named(&self, label: Option<&syn::Lifetime>) -> Option<&Frame> {
        self.frames.iter().rev().find(|frame| frame.is_named(label))
    }
}

fn not_a_statement(expr: &Expr) -> Error {
    Error::new_spanned(expr, "not a ferisc statement")
}

/// Asks Rust for `member` of an instruction.
fn step_member(member: TokenStream) -> TokenStream {
    quote!(let _ = |__ferisc_step: ::ferisc::builtins::Step| __ferisc_step.#member;)
}

/// A `let`, which holds a build-time value under a free name.
fn lower_local(local: &Local) -> syn::Result<TokenStream> {
    if let Some(ident) = bound_register(&local.pat) {
        return Err(Error::new_spanned(
            &ident,
            format!("`{ident}` is a state machine register, pick another name"),
        ));
    }
    if let Some(init) = &local.init
        && SourceTokens::from_node(&init.expr).mentions_register()
    {
        return Err(Error::new_spanned(
            &init.expr,
            "registers only exist on the chip: a `let` holds a build-time value",
        ));
    }
    Ok(local.to_token_stream())
}

/// The last name of `pat` that is a register.
fn bound_register(pat: &Pat) -> Option<Ident> {
    struct Bound(Option<Ident>);
    impl<'ast> Visit<'ast> for Bound {
        fn visit_pat_ident(&mut self, node: &'ast PatIdent) {
            if (Word { ident: &node.ident }).is_register() {
                self.0 = Some(node.ident.clone());
            }
        }
    }
    let mut bound = Bound(None);
    bound.visit_pat(pat);
    bound.0
}
