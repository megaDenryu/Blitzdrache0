//! agyの会話の置き場: agy が会話ごとのディレクトリを置くディレクトリ(`~/.gemini/antigravity-cli/brain/`)。ある時点の会話の識別子の集まりと、増えた会話の記録を答える。
//!
//! 会話の記録は、各会話のディレクトリの `.system_generated/logs/transcript.jsonl` である。読めない記録を持つ会話は、記録が無い会話として飛ばす。他の検査や利用者の会話も、この置き場に同じ形で並ぶためである。

use std::io::ErrorKind;

use blitz_file::{ディレクトリの中の項目, 絶対ディレクトリパス};

use super::会話のiddef::会話のid;
use super::会話のidsetdef::会話のidSet;
use super::会話の記録def::会話の記録;

blitz_file::パスの木! {
    /// agy の会話ごとのディレクトリの中で、会話の記録を持つもの。
    会話のディレクトリの中のパス {
        /// agy が書く記録を置くディレクトリ。
        システムが書いたもの: ディレクトリ(システムが書いたもののパス) = ".system_generated" {
            /// 会話のログを置くディレクトリ。
            ログ: ディレクトリ(ログのパス) = "logs" {
                /// 会話の中身を1行ずつ JSON で書いた記録。
                会話の記録: ファイル = "transcript.jsonl",
            },
        },
    }
}

/// agy が会話ごとのディレクトリを置くディレクトリ。
pub(crate) struct Agyの会話の置き場 {
    ディレクトリ: 絶対ディレクトリパス,
}

impl Agyの会話の置き場 {
    /// 会話の置き場のディレクトリを持つ。
    pub(crate) fn new(ディレクトリ: 絶対ディレクトリパス) -> Self {
        Self { ディレクトリ }
    }

    /// 今ある会話の識別子の集まり。置き場がまだ無ければ空である。
    pub(crate) fn try_会話の識別子を並べる(&self) -> std::io::Result<会話のidSet> {
        Ok(self.try_会話のディレクトリを並べる()?.iter().map(会話の識別子).collect())
    }

    /// 前の時点に無かった会話のうち、記録を読めたものの記録。
    pub(crate) fn try_増えた会話の記録を読む(&self, 前: &会話のidSet) -> std::io::Result<Vec<会話の記録>> {
        let 増えた会話一覧 = self.try_会話のディレクトリを並べる()?.into_iter().filter(|ディレクトリ| !前.含むか(&会話の識別子(ディレクトリ)));
        Ok(増えた会話一覧.filter_map(|ディレクトリ| 記録を読む(&ディレクトリ)).collect())
    }

    fn try_会話のディレクトリを並べる(&self) -> std::io::Result<Vec<絶対ディレクトリパス>> {
        match self.ディレクトリ.try_中身を並べる() {
            Ok(項目一覧) => Ok(項目一覧.into_iter().filter_map(会話のディレクトリ).collect()),
            Err(誤り) if 誤り.kind() == ErrorKind::NotFound => Ok(Vec::new()),
            Err(誤り) => Err(誤り),
        }
    }
}

fn 会話の識別子(ディレクトリ: &絶対ディレクトリパス) -> 会話のid {
    会話のid::new(ディレクトリ.名前の表記())
}

fn 記録を読む(ディレクトリ: &絶対ディレクトリパス) -> Option<会話の記録> {
    let 本文 = 会話のディレクトリの中のパス::ルートから組み立てる(ディレクトリ.clone()).システムが書いたもの().ログ().会話の記録().try_文字列として読む().ok()?;
    Some(会話の記録::new(会話の識別子(ディレクトリ), 本文))
}

fn 会話のディレクトリ(項目: ディレクトリの中の項目) -> Option<絶対ディレクトリパス> {
    match 項目 {
        ディレクトリの中の項目::ディレクトリ(ディレクトリ) => Some(ディレクトリ),
        ディレクトリの中の項目::ファイル(_) => None,
    }
}
