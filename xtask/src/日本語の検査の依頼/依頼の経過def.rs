//! 依頼の経過: Gemini を呼んだ回数と、やり直した理由、やり直しを同じ会話で続けたか新しい会話で呼んだか。やり直しは1回までである。

use std::fmt;

use super::やり直しの理由def::やり直しの理由;
use super::会話の続け方def::会話の続け方;

/// 1回の依頼で Gemini をどう呼んだか。
pub(crate) enum 依頼の経過 {
    やり直さなかった,
    やり直した { 理由: やり直しの理由, 続け方: 会話の続け方 },
}

impl fmt::Display for 依頼の経過 {
    fn fmt(&self, 書き先: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::やり直さなかった => write!(書き先, "Gemini を1回呼んだ(やり直していない)"),
            Self::やり直した { 理由, 続け方 } => write!(書き先, "Gemini を2回呼んだ(やり直した理由: {理由}。{続け方}やり直した)"),
        }
    }
}
