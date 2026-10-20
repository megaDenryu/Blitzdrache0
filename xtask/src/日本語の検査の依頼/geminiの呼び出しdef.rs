//! Geminiの呼び出し: Gemini を呼び出すスクリプト(`~/.claude/scripts/agy-bash.sh`)を bash で起動し、文を渡す係。スクリプト・bash・作業ディレクトリ・モデル・応答を待つ秒数・agy の会話の置き場を保持する。
//!
//! 起動のしかたは `bash <agy-bash.sh> "<文>" "<リポジトリのルート>" <秒数> readonly <モデル> [conversation:<会話のid>]` である。`readonly` は、Gemini に編集の権限を自動では渡さない指定である。
//! 末尾の `conversation:<会話のid>` は、新しい会話でなく、その会話を `agy --conversation` で再開する指定である。この指定を受け取れるのは、スクリプトの第6引数を `conversation:` で始まる値に対応させた版である。
//! 新しい会話で呼ぶときは、依頼文の先頭に会話の目印を付け、呼び出しの前後で増えた会話の記録から目印を含むものを探して、その呼び出しが作った会話の識別子を特定する。並行して別の検査が agy を呼んでいても取り違えないためである。
//! やり直すかどうかの判定は `Geminiの出力` が持ち、やり直しの手順は `Geminiへの依頼の係` が持つ。この係は1回の呼び出しだけを行う。
//! 新しい会話で呼ぶ前に、前の回の結果のファイルを消す。残っていると、Gemini が結果を書かなかったことを見分けられないためである。同じ会話で続けるときは消さない。形の誤りを直させるときに、直す元のファイルが要るためである。

use blitz_file::{絶対ディレクトリパス, 絶対ファイルパス};

use super::agyの会話の置き場def::Agyの会話の置き場;
use super::bashの実行ファイルdef::Bashの実行ファイル;
use super::geminiのモデルdef::Geminiのモデル;
use super::geminiの出力def::Geminiの出力;
use super::会話のiddef::会話のid;
use super::会話の目印def::会話の目印;
use super::依頼の失敗def::日本語の検査の依頼Error;
use super::依頼文def::依頼文;
use super::利用者のホームのパスdef::利用者のホームのパス;
use super::呼び出しの結末def::呼び出しの結末;
use super::応答を待つ秒数def::応答を待つ秒数;

/// Gemini に編集の権限を自動では渡さない指定。
const 読むだけの指定: &str = "readonly";
/// 会話を再開する指定の頭。続けて会話の識別子を書く。
const 会話を再開する指定の頭: &str = "conversation:";

/// Gemini を呼び出す係。
pub(crate) struct Geminiの呼び出し {
    bash: Bashの実行ファイル,
    スクリプト: 絶対ファイルパス,
    作業ディレクトリ: 絶対ディレクトリパス,
    モデル: Geminiのモデル,
    待つ秒数: 応答を待つ秒数,
    会話の置き場: Agyの会話の置き場,
}

impl Geminiの呼び出し {
    /// 利用者のホーム(環境変数 `USERPROFILE`、無ければ `HOME`)の下のスクリプトと、Git for Windows の bash を探して組む。
    pub(crate) fn try_環境から組む(作業ディレクトリ: 絶対ディレクトリパス, モデル: Geminiのモデル, 待つ秒数: 応答を待つ秒数) -> Result<Self, 日本語の検査の依頼Error> {
        let ホーム = 絶対ディレクトリパス::try_from環境変数("USERPROFILE")
            .or_else(|_| 絶対ディレクトリパス::try_from環境変数("HOME"))
            .map_err(|_| 日本語の検査の依頼Error::ホームが分からない)?;
        let ホームの中 = 利用者のホームのパス::ルートから組み立てる(ホーム);
        let スクリプト = ホームの中.claudeの設定().スクリプト().agyを起動するスクリプト().clone();
        if !スクリプト.在るか() {
            return Err(日本語の検査の依頼Error::スクリプトが無い { パス: スクリプト.to_string() });
        }
        let bash = Bashの実行ファイル::find環境から().ok_or(日本語の検査の依頼Error::Bashが見つからない)?;
        let 会話の置き場 = Agyの会話の置き場::new(ホームの中.geminiの設定().antigravityのcli().会話の置き場().このディレクトリ().clone());
        Ok(Self {
            bash,
            スクリプト,
            作業ディレクトリ,
            モデル,
            待つ秒数,
            会話の置き場,
        })
    }

    /// 新しい会話で依頼文を渡す。結果のファイルは、Gemini が結果を書くファイルである。
    /// 会話の識別子を特定できなければ(会話が作られなかったか、会話の置き場を読めなければ)、結末の会話は無しになる。
    pub(crate) fn try_新しい会話で呼ぶ(&self, 依頼文: &依頼文, 結果のファイル: &絶対ファイルパス) -> Result<呼び出しの結末, 日本語の検査の依頼Error> {
        if 結果のファイル.在るか() {
            結果のファイル.try_消す().map_err(|誤り| 日本語の検査の依頼Error::ファイルを消せない {
                パス: 結果のファイル.to_string(), 誤り
            })?;
        }
        let 前の会話一覧 = self.会話の置き場.try_会話の識別子を並べる().ok();
        let 目印 = 会話の目印::from現在();
        let 出力 = self.try_呼ぶ(&目印.依頼文の先頭へ付ける(依頼文.本文()), None)?;
        let 会話 = 前の会話一覧.and_then(|前| self.会話の置き場.try_増えた会話の記録を読む(&前).ok()).and_then(|記録一覧| 目印.find会話(&記録一覧));
        Ok(呼び出しの結末::new(出力, 会話))
    }

    /// 前の呼び出しが作った会話を再開して、文を渡す。結果のファイルは消さない。
    pub(crate) fn try_会話を続ける(&self, 会話: &会話のid, 文: &str) -> Result<Geminiの出力, 日本語の検査の依頼Error> {
        self.try_呼ぶ(文, Some(会話))
    }

    fn try_呼ぶ(&self, 文: &str, 再開する会話: Option<&会話のid>) -> Result<Geminiの出力, 日本語の検査の依頼Error> {
        let mut コマンド = self.bash.toコマンド();
        コマンド
            .arg(self.スクリプト.外部の道具へ渡すパス())
            .arg(文)
            .arg(self.作業ディレクトリ.外部の道具へ渡すパス())
            .arg(self.待つ秒数.to_string())
            .arg(読むだけの指定)
            .arg(self.モデル.to_string());
        if let Some(会話) = 再開する会話 {
            コマンド.arg(format!("{会話を再開する指定の頭}{会話}"));
        }
        let 終わったプロセスの出力 = コマンド.output().map_err(|誤り| 日本語の検査の依頼Error::Bashを起動できない { 誤り })?;
        Ok(Geminiの出力::from終わったプロセスの出力(&終わったプロセスの出力))
    }
}
