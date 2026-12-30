//! Procedural macros behind ferisc's Rust frontend. Use them through the
//! `ferisc` crate, which documents the language they accept.

mod check;
mod compile;

use proc_macro::TokenStream;
use quote::quote;
use syn::parse::{Parse, ParseStream};
use syn::{Block, Expr, FnArg, Ident, ItemFn, Pat, ReturnType, Stmt, Token};

/// Program options: the side-set width and the state machine settings of
/// `ferisc::config::Config`.
const OPTIONS: [&str; 8] = [
    "side_set",
    "out_count",
    "set_count",
    "jmp_irq",
    "wait_timeout",
    "shift",
    "coder",
    "timing",
];

/// Options that are flags: a bare name means `= true`.
const FLAG_OPTIONS: [&str; 1] = ["wait_timeout"];

/// Fields of `ferisc::config::Shift` and `Coder`; flags first.
const SHIFT_FIELDS: (&[&str], &[&str]) = (
    &["autopush", "autopull", "in_right", "out_right"],
    &["push_threshold", "pull_threshold", "tx_link"],
);
const CODER_FIELDS: (&[&str], &[&str]) = (
    &[
        "tx",
        "rx",
        "nrzi",
        "stuff_ones",
        "resync",
        "manchester",
        "crc32",
    ],
    &["stuff_len", "bit_steps", "crc_poly", "crc_poly32"],
);
/// Fields of `timing(..)`, the program's timing contract.
const TIMING_FIELDS: (&[&str], &[&str]) = (
    &["data_dependent", "computed_jump"],
    &["steps", "after_wait"],
);

enum OptionValue {
    /// `name = value`
    Value(Expr),
    /// `shift(out_right, autopull, pull_threshold = 8)`: the default with
    /// these fields changed, a bare flag meaning `true`.
    Fields(Vec<(Ident, Option<Expr>)>),
}

/// Options of a program, each at most once.
#[derive(Default)]
struct Options(Vec<(Ident, OptionValue)>);

fn is_option(name: &Ident) -> bool {
    OPTIONS.iter().any(|option| name == option)
}

fn is_flag_option(name: &Ident) -> bool {
    FLAG_OPTIONS.iter().any(|option| name == option)
}

impl Options {
    /// One option, after its name: `= value` or `(fields)`.
    fn parse_one(&mut self, name: Ident, input: ParseStream) -> syn::Result<()> {
        if !is_option(&name) {
            return Err(syn::Error::new(
                name.span(),
                format!(
                    "unknown option `{name}`, expected one of {}",
                    OPTIONS.join(", ")
                ),
            ));
        }
        if self.0.iter().any(|(seen, _)| *seen == name) {
            return Err(syn::Error::new(
                name.span(),
                format!("`{name}` is given twice"),
            ));
        }
        let value = if input.peek(syn::token::Paren) {
            let (flags, values) = match name.to_string().as_str() {
                "shift" => SHIFT_FIELDS,
                "coder" => CODER_FIELDS,
                "timing" => TIMING_FIELDS,
                _ => {
                    return Err(syn::Error::new(
                        name.span(),
                        format!("write `{name} = value`"),
                    ));
                }
            };
            let content;
            syn::parenthesized!(content in input);
            let mut fields = Vec::new();
            while !content.is_empty() {
                let field: Ident = content.parse()?;
                let value = if content.peek(Token![=]) {
                    content.parse::<Token![=]>()?;
                    Some(content.parse::<Expr>()?)
                } else {
                    None
                };
                let known = |list: &[&str]| list.iter().any(|known| field == known);
                if !known(flags) && !known(values) {
                    let all: Vec<&str> = flags.iter().chain(values).copied().collect();
                    return Err(syn::Error::new(
                        field.span(),
                        format!(
                            "`{name}` has no field `{field}`, expected one of {}",
                            all.join(", ")
                        ),
                    ));
                }
                if value.is_none() && !known(flags) {
                    return Err(syn::Error::new(
                        field.span(),
                        format!("give `{field}` a value: `{field} = n`"),
                    ));
                }
                fields.push((field, value));
                if !content.is_empty() {
                    content.parse::<Token![,]>()?;
                }
            }
            OptionValue::Fields(fields)
        } else if is_flag_option(&name) && !input.peek(Token![=]) {
            OptionValue::Value(syn::parse_quote!(true))
        } else {
            input.parse::<Token![=]>()?;
            OptionValue::Value(input.parse()?)
        };
        self.0.push((name, value));
        Ok(())
    }

    fn get(&self, name: &str) -> Option<&OptionValue> {
        self.0
            .iter()
            .find(|(option, _)| option == name)
            .map(|(_, value)| value)
    }
}

/// `#[program]`, `#[program(side_set = 1, out_count = 1, shift(autopull))]`.
impl Parse for Options {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let mut options = Options::default();
        while !input.is_empty() {
            let name: Ident = input.parse()?;
            options.parse_one(name, input)?;
            if !input.is_empty() {
                input.parse::<Token![,]>()?;
            }
        }
        Ok(options)
    }
}

/// Body of `code!`: options as statements (`side_set = 1;`,
/// `shift(autopull);`), then the program.
struct Inline {
    options: Options,
    stmts: Vec<Stmt>,
}

impl Parse for Inline {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let mut options = Options::default();
        while input.peek(Ident)
            && (input.peek2(Token![=]) && !input.peek2(Token![==])
                || input.peek2(syn::token::Paren)
                || input.peek2(Token![;]) && is_flag_option(&input.fork().parse()?))
        {
            let name: Ident = input.fork().parse()?;
            let fields = input.peek2(syn::token::Paren);
            if !is_option(&name) || fields && name != "shift" && name != "coder" && name != "timing"
            {
                break;
            }
            input.parse::<Ident>()?;
            options.parse_one(name, input)?;
            input.parse::<Token![;]>()?;
        }
        Ok(Inline {
            options,
            stmts: Block::parse_within(input)?,
        })
    }
}

fn check_signature(function: &ItemFn) -> syn::Result<()> {
    let signature = &function.sig;
    if let ReturnType::Type(_, ty) = &signature.output {
        return Err(syn::Error::new_spanned(
            ty,
            "a ferisc function describes instructions and returns nothing",
        ));
    }
    if let Some(token) = signature.asyncness {
        return Err(syn::Error::new_spanned(
            token,
            "a ferisc function cannot be async",
        ));
    }
    for input in &signature.inputs {
        if let FnArg::Typed(typed) = input
            && let Pat::Ident(pat) = &*typed.pat
            && compile::is_register(&pat.ident)
        {
            return Err(syn::Error::new_spanned(
                &pat.ident,
                format!(
                    "`{}` is a state machine register, pick another parameter name",
                    pat.ident
                ),
            ));
        }
    }
    Ok(())
}

/// A parameter of a `#[program]` function, as its timing contract sees it.
pub(crate) struct Param {
    pub(crate) name: Ident,
    /// `u8`, `u16`, ..., `bool`; `None` for any other type.
    pub(crate) kind: Option<String>,
}

fn params(function: &ItemFn) -> Vec<Param> {
    function
        .sig
        .inputs
        .iter()
        .filter_map(|input| match input {
            FnArg::Typed(typed) => match &*typed.pat {
                Pat::Ident(pat) => Some(Param {
                    name: pat.ident.clone(),
                    kind: match &*typed.ty {
                        syn::Type::Path(path) => {
                            path.path.get_ident().map(ToString::to_string).filter(|ty| {
                                [
                                    "u8", "u16", "u32", "u64", "usize", "i8", "i16", "i32", "i64",
                                    "isize", "bool",
                                ]
                                .contains(&ty.as_str())
                            })
                        }
                        _ => None,
                    },
                }),
                _ => None,
            },
            _ => None,
        })
        .collect()
}

/// The fields of `timing(..)`: allowed step counts between events and
/// after a `wait` (array expressions), and the two waivers.
#[derive(Default)]
pub(crate) struct TimingSpec {
    pub(crate) steps: Option<Expr>,
    pub(crate) after_wait: Option<Expr>,
    pub(crate) data_dependent: bool,
    pub(crate) computed_jump: bool,
}

fn timing_spec(options: &Options) -> syn::Result<Option<TimingSpec>> {
    let Some(value) = options.get("timing") else {
        return Ok(None);
    };
    let OptionValue::Fields(fields) = value else {
        return Err(syn::Error::new(
            proc_macro2::Span::call_site(),
            "write `timing(steps = [..], after_wait = [..], data_dependent, computed_jump)`",
        ));
    };
    let mut spec = TimingSpec::default();
    for (field, value) in fields {
        let flag = || match value {
            None => Ok(true),
            Some(Expr::Lit(syn::ExprLit {
                lit: syn::Lit::Bool(b),
                ..
            })) => Ok(b.value),
            Some(other) => Err(syn::Error::new_spanned(other, "write `true` or `false`")),
        };
        match field.to_string().as_str() {
            "steps" => spec.steps = value.clone(),
            "after_wait" => spec.after_wait = value.clone(),
            "data_dependent" => spec.data_dependent = flag()?,
            "computed_jump" => spec.computed_jump = flag()?,
            _ => unreachable!("fields are checked when parsed"),
        }
    }
    Ok(Some(spec))
}

/// The `Contract` of `spec`, with each integer or `bool` parameter a `u32`.
fn contract_expr(spec: &TimingSpec, params: &[Param]) -> proc_macro2::TokenStream {
    let shadows = params.iter().filter(|p| p.kind.is_some()).map(|p| {
        let name = &p.name;
        quote!(#[allow(unused_variables)] let #name = #name as u32;)
    });
    let list = |expr: &Option<Expr>| match expr {
        Some(expr) => quote!(#expr),
        None => quote!([0u32; 0]),
    };
    let (steps, after_wait) = (list(&spec.steps), list(&spec.after_wait));
    let (data_dependent, computed_jump) = (spec.data_dependent, spec.computed_jump);
    quote! {{
        #(#shadows)*
        ::ferisc::timing::Contract::from_steps::<u32>(#steps, #after_wait, #data_dependent, #computed_jump)
    }}
}

fn program_expr(
    name: &str,
    options: &Options,
    stmts: &[Stmt],
    params: &[Param],
) -> syn::Result<proc_macro2::TokenStream> {
    let builder = compile::builder_ident();
    let body = compile::body(stmts, true);
    // The timing contract, checked on every build.
    let certify = timing_spec(options)?.map(|spec| {
        let contract = contract_expr(&spec, params);
        quote! {
            if let ::core::result::Result::Err(refusal) = #contract.certify(&program) {
                let reasons: ::std::vec::Vec<::std::string::String> = refusal
                    .violations
                    .iter()
                    .map(|v| ::std::format!("  - {}", v.describe(&__ferisc_sources)))
                    .collect();
                ::core::panic!(
                    "ferisc program `{}::{}` breaks its timing contract:\n{}",
                    ::core::module_path!(),
                    #name,
                    reasons.join("\n")
                )
            }
        }
    });
    let side_set = match options.get("side_set") {
        Some(OptionValue::Value(expr)) => quote!(#expr),
        _ => quote!(0u8),
    };
    // `Shift` and `Coder` are in scope in their values.
    let settings = [("shift", quote!(Shift)), ("coder", quote!(Coder))].map(|(option, ty)| {
        let field = Ident::new(option, proc_macro2::Span::call_site());
        let value = match options.get(option)? {
            OptionValue::Value(value) => quote! {{
                #[allow(unused_imports)]
                use ::ferisc::config::{Coder, Shift};
                #value
            }},
            OptionValue::Fields(fields) => {
                let fields = fields.iter().map(|(field, value)| {
                    let value = value
                        .as_ref()
                        .map_or_else(|| quote!(true), |value| quote!(#value));
                    // `tx_link = n` names the source: the field is an Option.
                    let value = if field == "tx_link" {
                        quote!(::core::option::Option::Some(#value))
                    } else {
                        value
                    };
                    quote!(__ferisc_setting.#field = #value;)
                });
                quote! {{
                    let mut __ferisc_setting = ::ferisc::config::#ty::default();
                    #(#fields)*
                    __ferisc_setting
                }}
            }
        };
        Some(quote!(__ferisc_program.config_mut().#field = #value;))
    });
    let counts = ["out_count", "set_count"].map(|option| {
        let Some(OptionValue::Value(value)) = options.get(option) else {
            return None;
        };
        let field = Ident::new(option, proc_macro2::Span::call_site());
        Some(quote! {
            let __ferisc_value = __ferisc_program.config_value(#value, #option);
            __ferisc_program.config_mut().#field = __ferisc_value;
        })
    });
    let jmp_irq = match options.get("jmp_irq") {
        Some(OptionValue::Value(value)) => Some(quote! {
            let __ferisc_value = __ferisc_program.config_value(#value, "jmp_irq");
            __ferisc_program.config_mut().jmp_irq = ::core::option::Option::Some(__ferisc_value);
        }),
        _ => None,
    };
    let wait_timeout = match options.get("wait_timeout") {
        Some(OptionValue::Value(value)) => Some(quote! {
            __ferisc_program.config_mut().wait_timeout = #value;
        }),
        _ => None,
    };
    let (settings, counts) = (
        settings.iter().flatten(),
        counts.iter().flatten().chain(&jmp_irq).chain(&wait_timeout),
    );
    // Option names point at their documentation, for hover in an editor.
    let option_refs = options
        .0
        .iter()
        .map(|(name, _)| quote!(let _ = ::ferisc::builtins::options::#name;));
    Ok(quote! {{
        { #(#option_refs)* }
        let mut __ferisc_program = ::ferisc::Builder::new(#side_set);
        #(#settings)*
        #(#counts)*
        {
            let #builder: &mut ::ferisc::Builder = &mut __ferisc_program;
            #body
        }
        match __ferisc_program.finish_with_sources() {
            ::core::result::Result::Ok((program, __ferisc_sources)) => {
                #certify
                let _ = __ferisc_sources;
                program
            }
            ::core::result::Result::Err(error) => {
                ::core::panic!("ferisc program `{}::{}`:\n{}", ::core::module_path!(), #name, error)
            }
        }
    }})
}

/// Turns a function into one that builds a ferisc [`Program`].
///
/// See the `ferisc` crate documentation for the language.
#[proc_macro_attribute]
pub fn program(args: TokenStream, item: TokenStream) -> TokenStream {
    let args = syn::parse_macro_input!(args as Options);
    let function = syn::parse_macro_input!(item as ItemFn);
    let expand = || -> syn::Result<proc_macro2::TokenStream> {
        check_signature(&function)?;
        let ItemFn {
            attrs,
            vis,
            sig,
            block,
            ..
        } = &function;
        let params = params(&function);
        let body = program_expr(&sig.ident.to_string(), &args, &block.stmts, &params)?;
        let (ident, generics, inputs) = (&sig.ident, &sig.generics, &sig.inputs);
        let where_clause = &sig.generics.where_clause;
        // A program that cannot be built whatever its parameters is a compile error.
        let side_set = match args.get("side_set") {
            Some(OptionValue::Value(expr)) => Some(expr),
            _ => None,
        };
        let mut errors = check::program(ident, side_set, compile::body(&block.stmts, true));
        // A path that breaks the timing contract, for any parameter values
        // the program accepts, is a compile error too. How many parameter
        // sets were checked is kept in a hidden constant, for the tests.
        let mut checked = None;
        if errors.is_empty()
            && let Some(spec) = timing_spec(&args)?
        {
            match check::timing(
                ident,
                side_set,
                compile::body(&block.stmts, true),
                &params,
                &spec,
            ) {
                Ok(n) => checked = Some(n),
                Err(broken) => errors = broken,
            }
        }
        let checked = checked.map(|n| {
            let constant = Ident::new(
                &format!(
                    "__FERISC_TIMING_CHECKED_{}",
                    ident.to_string().to_uppercase()
                ),
                ident.span(),
            );
            quote! {
                /// Parameter sets whose timing `#[program(timing(..))]` checked
                /// when this was compiled (0: checked at build time only).
                #[doc(hidden)]
                #vis const #constant: usize = #n;
            }
        });
        let errors = errors.into_iter().map(syn::Error::into_compile_error);
        Ok(quote! {
            #(#attrs)*
            #vis fn #ident #generics (#inputs) -> ::ferisc::Program #where_clause #body
            #checked
            #(#errors)*
        })
    };
    expand()
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Turns a function into a piece of program that `#[program]` functions and
/// other fragments inline by calling it.
///
/// See the `ferisc` crate documentation for the language.
#[proc_macro_attribute]
pub fn fragment(args: TokenStream, item: TokenStream) -> TokenStream {
    let function = syn::parse_macro_input!(item as ItemFn);
    let expand = || -> syn::Result<proc_macro2::TokenStream> {
        if !args.is_empty() {
            return Err(syn::Error::new(
                proc_macro2::Span::call_site(),
                "`#[fragment]` takes no option",
            ));
        }
        check_signature(&function)?;
        let ItemFn {
            attrs,
            vis,
            sig,
            block,
            ..
        } = &function;
        let builder = compile::builder_ident();
        let body = compile::body(&block.stmts, false);
        let (ident, generics, inputs) = (&sig.ident, &sig.generics, &sig.inputs);
        let where_clause = &sig.generics.where_clause;
        // The signature stays the one written, so that an editor shows its
        // parameters at a call; the builder comes with the call instead.
        Ok(quote! {
            #(#attrs)*
            #vis fn #ident #generics (#inputs) -> impl ::ferisc::Fragment #where_clause {
                move |#builder: &mut ::ferisc::Builder| {
                    #body
                }
            }
        })
    };
    expand()
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// An expression that builds a [`Program`] from the statements it is given:
/// `code! { pull(); shift_out(pins, 8); }`. Program options come first, as
/// statements: `side_set = 1; out_count = 1;`.
#[proc_macro]
pub fn code(input: TokenStream) -> TokenStream {
    let Inline { options, stmts } = syn::parse_macro_input!(input as Inline);
    program_expr("code!", &options, &stmts, &[])
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}
