//! What a decoder reads.

use crate::trace::CycleSpan;
use serde::Serialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum FrameKind {
    #[serde(rename = "data")]
    Data,
    /// Start, stop, reset.
    #[serde(rename = "ctrl")]
    Control,
    #[serde(rename = "ack")]
    Acknowledged,
    #[serde(rename = "nack")]
    NotAcknowledged,
    #[serde(rename = "err")]
    Error,
}

/// One frame of a protocol, as the page draws it under the waveforms.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Frame {
    #[serde(rename = "start")]
    pub start_cycle: u64,
    #[serde(rename = "end")]
    pub end_cycle: u64,
    pub text: String,
    pub kind: FrameKind,
    /// The data of the frame, which a check compares.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<u32>,
    /// A CSS colour to draw it in.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
}

impl Frame {
    pub fn with_value(span: CycleSpan, kind: FrameKind, text: String, value: u32) -> Self {
        Frame {
            value: Some(value),
            ..Frame::without_value(span, kind, text)
        }
    }

    pub fn without_value(span: CycleSpan, kind: FrameKind, text: String) -> Self {
        Frame {
            start_cycle: span.begin_cycle,
            end_cycle: span.end_cycle,
            text,
            kind,
            value: None,
            color: None,
        }
    }
}
