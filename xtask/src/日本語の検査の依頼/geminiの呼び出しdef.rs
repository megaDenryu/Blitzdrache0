//! Geminiの呼び出し: Gemini を呼び出すスクリプト(`~/.claude/scripts/agy-bash.sh`)を bash で起こし、依頼文を渡す係。スクリプト・bash・作業ディレクトリ・モデル・応答を待つ秒数を保持する。
//!
//! 起こし方は `bash <agy-bash.sh> "<依頼文>" "<リポジトリのルート>" <秒数> readonly <モデル>` である。`readonly` は、Gemini に編集の権限を自動では渡さない指定である。
//! やり直しは同じ依頼文で1回だけ行い、2回目も駄目なら、2回目の出力を持たせた失敗を返す。やり直すかどうかの判定は `Geminiの出力` が持つ。
//! 呼び出しの前に、前の回の結果のファイルを消す。残っていると、Gemini が結果を書かなかったことを見分けられないためである。

use std::fmt;

use blitz_file::{絶対ディレクトリパス, 絶対ファイルパス};

use super::bashの実行ファイルdef::Bashの実行ファイル;
use super::geminiのモデルdef::Geminiのモデル;
use super::geminiの出力def::{Geminiの出力, やり直しの理由};
use super::依頼の失敗def::日本語の検査の依頼Error;
use super::依頼文def::依頼文;
use super::応答を待つ秒数def::応答を待つ秒数;

blitz_file::パスの木! {
    /// 利用者のホームの中で、Gemini を呼び出すスクリプトが入るもの。
    利用者のホームのパス {
        /// Claude Code の利用者ごとの設定のディレクトリ。
        claudeの設定: ディレクトリ(Claudeの設定のパス) = ".claude" {
            /// 利用者が書いたスクリプトを置くディレクトリ。
            スクリプト: ディレクトリ(スクリプトを置くディレクトリのパス) = "scripts" {
                /// agy(Gemini を動かす道具)を bash から起こすスクリプト。
                agyを起こすスクリプト: ファイル = "agy-bash.sh",
            },
        },
    }
}

/// Gemini に編集の権限を自動では渡さない指定。
const 読むだけの指定: &str = "readonly";

/// Gemini を呼んだ回数と、やり直した理由。
pub(crate) struct 依頼の経過 {
    呼んだ回数: usize,
    やり直しの理由: Option<やり直しの理由>,
}

/// Gemini を呼び出す係。
pub(crate) struct Geminiの呼び出し {
    bash: Bashの実行ファイル,
    スクリプト: 絶対ファイルパス,
    作業ディレクトリ: 絶対ディレクトリパス,
    モデル: Geminiのモデル,
    待つ秒数: 応答を待つ秒数,
}

impl Geminiの呼び出し {
    /// 利用者のホーム(環境変数 `USERPROFILE`、無ければ `HOME`)の下のスクリプトと、Git for Windows の bash を探して組む。
    pub(crate) fn try_環境から組む(作業ディレクトリ: 絶対ディレクトリパス, モデル: Geminiのモデル, 待つ秒数: 応答を待つ秒数) -> Result<Self, 日本語の検査の依頼Error> {
        let ホーム = 絶対ディレクトリパス::try_from環境変数("USERPROFILE")
            .or_else(|_| 絶対ディレクトリパス::try_from環境変数("HOME"))
            .map_err(|_| 日本語の検査の依頼Error::ホームが分からない)?;
        let スクリプト = 利用者のホームのパス::ルートから組み立てる(ホーム).claudeの設定().スクリプト().agyを起こすスクリプト().clone();
        if !スクリプト.在るか() {
            return Err(日本語の検査の依頼Error::スクリプトが無い { パス: スクリプト.to_string() });
        }
        let bash = Bashの実行ファイル::find環境から().ok_or(日本語の検査の依頼Error::Bashが見つからない)?;
        Ok(Self {
            bash,
            スクリプト,
            作業ディレクトリ,
            モデル,
            待つ秒数,
        })
    }

    /// 依頼文を渡し、やり直しの理由があれば同じ依頼文で1回だけやり直す。結果のファイルは、Gemini が結果を書くファイルである。
    pub(crate) fn try_やり直しを1回まで許して依頼する(&self, 依頼文: &依頼文, 結果のファイル: &絶対ファイルパス) -> Result<依頼の経過, 日本語の検査の依頼Error> {
        let 最初の回の理由 = self.try_1回依頼する(依頼文, 結果のファイル)?.1;
        let Some(最初の回の理由) = 最初の回の理由 else {
            return Ok(依頼の経過 {
                呼んだ回数: 1, やり直しの理由: None
            });
        };
        println!("[xtask] gemini-japanese-check: {最初の回の理由}。同じ依頼文でやり直す");
        match self.try_1回依頼する(依頼文, 結果のファイル)? {
            (_, None) => Ok(依頼の経過 {
                呼んだ回数: 2,
                やり直しの理由: Some(最初の回の理由),
            }),
            (出力, Some(やり直した回の理由)) => Err(日本語の検査の依頼Error::やり直しても応答が得られない {
                理由: やり直した回の理由,
                出力: 出力.本文().to_string(),
            }),
        }
    }

    fn try_1回依頼する(&self, 依頼文: &依頼文, 結果のファイル: &絶対ファイルパス) -> Result<(Geminiの出力, Option<やり直しの理由>), 日本語の検査の依頼Error> {
        if 結果のファイル.在るか() {
            結果のファイル.try_消す().map_err(|誤り| 日本語の検査の依頼Error::ファイルを消せない {
                パス: 結果のファイル.to_string(), 誤り
            })?;
        }
        let 終わったプロセスの出力 = self
            .bash
            .toコマンド()
            .arg(self.スクリプト.外部の道具へ渡すパス())
            .arg(依頼文.本文())
            .arg(self.作業ディレクトリ.外部の道具へ渡すパス())
            .arg(self.待つ秒数.to_string())
            .arg(読むだけの指定)
            .arg(self.モデル.to_string())
            .output()
            .map_err(|誤り| 日本語の検査の依頼Error::Bashを起動できない { 誤り })?;
        let 出力 = Geminiの出力::from終わったプロセスの出力(&終わったプロセスの出力);
        let 理由 = 出力.やり直しの理由を判定する(結果のファイル.在るか());
        Ok((出力, 理由))
    }
}

impl fmt::Display for 依頼の経過 {
    fn fmt(&self, 書き先: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.やり直しの理由 {
            Some(理由) => write!(書き先, "Gemini を{}回呼んだ(やり直した理由: {理由})", self.呼んだ回数),
            None => write!(書き先, "Gemini を{}回呼んだ(やり直していない)", self.呼んだ回数),
        }
    }
}
