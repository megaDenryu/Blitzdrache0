//! 会話の記録: agy が1回の会話の中身を書き残すファイル(`<会話のid>/.system_generated/logs/transcript.jsonl`)の本文と、その会話の識別子の組。

use super::会話のiddef::会話のid;

/// 1回の会話の識別子と、会話の記録の本文。
pub(crate) struct 会話の記録 {
    会話: 会話のid,
    本文: String,
}

impl 会話の記録 {
    /// 会話の識別子と、会話の記録の本文を持つ。
    pub(crate) fn new(会話: 会話のid, 本文: String) -> Self {
        Self { 会話, 本文 }
    }

    /// この記録を残した会話の識別子。
    pub(crate) fn 会話(&self) -> &会話のid {
        &self.会話
    }

    /// 会話の記録の本文。
    pub(crate) fn 本文(&self) -> &str {
        &self.本文
    }
}
