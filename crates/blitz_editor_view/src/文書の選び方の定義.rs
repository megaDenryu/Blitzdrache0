//! 文書の選び方: 保存先と開く文書の選択・未保存の文書を手放す前の確認・失敗の知らせを、OS 標準の画面(rfd)で行うか、決めた値で答えるかの区別。
//!
//! rfd を呼ぶのは、このクレートの中でこのファイルだけである(判断19)。人が使う起動は必ず OS 標準の画面の選択肢を作り、画面の確かめの起動だけが決めた保存先の選択肢を作る。
//! 決めた保存先の選択肢を置くのは、OS 標準の画面を機械で操作できず、editor-smoke が一仕事を通すには画面を出さない経路が要るためである。
//! 注意: OS 標準の画面は、閉じるまで呼び出したスレッド(イベントループのスレッド)を止める。親のウィンドウを渡していないため、画面はエディターのウィンドウに対してモーダルにならない。
//! 参照: `_doc/設計/ネイティブ版エディター基盤.md`「判断19」、`_doc/設計/ネイティブ版エディターの操作と保存.md`「文書の開閉の手順」。

use std::fmt::Display;

use blitz_design::{M不変データ, M値オブジェクト};
use blitz_editor_core::{保存先, 文書の拡張子};
use rfd::{FileDialog, MessageButtons, MessageDialog, MessageDialogResult, MessageLevel};

/// 保存先の選択の画面の絞り込みに出す、ファイルの種類の名前。
const ファイルの種類の名前: &str = "エディターの文書";
/// 確認の画面の3つの選択肢の文言。rfd が文言を出せない OS の画面では、はい・いいえ・キャンセルの順に当たる。
const 保存して閉じる文言: &str = "保存して閉じる";
const 保存せずに閉じる文言: &str = "保存せずに閉じる";
const キャンセル文言: &str = "キャンセル";

/// 未保存の文書を手放す前の答えとは、確認の画面で利用者が選んだ、保存して閉じる・保存せずに閉じる・キャンセルのどれかのことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum 未保存の文書を手放す前の答え {
    /// 保存する手順を行ってから手放す。
    保存して閉じる,
    /// 保存せずに手放す。
    保存せずに閉じる,
    /// 閉じる・新しく作る・開くの操作を取りやめ、今の文書をそのまま残す。
    キャンセル,
}

impl M不変データ for 未保存の文書を手放す前の答え {}
impl M値オブジェクト for 未保存の文書を手放す前の答え {}

/// 文書の選び方とは、OS 標準の画面で利用者に選ばせるか、画面の確かめの計画が決めた保存先を使うかの区別のことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum 文書の選び方 {
    /// 人が使う起動。保存先と開く文書を OS 標準の画面で選ばせ、確認と失敗の知らせも OS 標準のメッセージの画面で出す。
    OS標準の画面で選ぶ,
    /// 画面の確かめの起動。新しく作るときも開くときもこの保存先を選んだことにし、確認には保存して閉じると答え、失敗は画面へ出さずに結果で返す。
    決めた保存先を使う(保存先),
}

impl M不変データ for 文書の選び方 {}
impl M値オブジェクト for 文書の選び方 {}

impl 文書の選び方 {
    // 新しい文書の保存先を選ぶ。キャンセルしたら無い。
    pub(crate) fn 新しく作る保存先を選ぶ(&self, 拡張子: 文書の拡張子) -> Option<保存先> {
        match self {
            Self::OS標準の画面で選ぶ => Self::絞り込んだ画面(拡張子).set_title("新しい文書の保存先を選ぶ").save_file().map(保存先::生成する),
            Self::決めた保存先を使う(保存先) => Some(保存先.clone()),
        }
    }

    // 開く文書を選ぶ。キャンセルしたら無い。
    pub(crate) fn 開く保存先を選ぶ(&self, 拡張子: 文書の拡張子) -> Option<保存先> {
        match self {
            Self::OS標準の画面で選ぶ => Self::絞り込んだ画面(拡張子).set_title("開く文書を選ぶ").pick_file().map(保存先::生成する),
            Self::決めた保存先を使う(保存先) => Some(保存先.clone()),
        }
    }

    // 未保存の文書を手放す前に、保存して閉じるか・保存せずに閉じるか・キャンセルかを聞く。
    pub(crate) fn 未保存の文書を手放す前に聞く(&self, 文書名: &str) -> 未保存の文書を手放す前の答え {
        let Self::OS標準の画面で選ぶ = self else {
            return 未保存の文書を手放す前の答え::保存して閉じる;
        };
        let 説明 = format!("「{文書名}」には保存していない変更がある。\n\nはい: {保存して閉じる文言}\nいいえ: {保存せずに閉じる文言}\nキャンセル: 閉じずに戻る");
        let 選んだもの = MessageDialog::new()
            .set_level(MessageLevel::Warning)
            .set_title("未保存の文書")
            .set_description(説明)
            .set_buttons(MessageButtons::YesNoCancelCustom(保存して閉じる文言.to_string(), 保存せずに閉じる文言.to_string(), キャンセル文言.to_string()))
            .show();
        // rfd の結果は外部の列挙であり、文言を出せる画面は文言を、出せない画面ははい・いいえ・キャンセルを返す。どれにも当たらない結果は、今の文書を残す側のキャンセルとして扱う。
        match 選んだもの {
            MessageDialogResult::Yes => 未保存の文書を手放す前の答え::保存して閉じる,
            MessageDialogResult::No => 未保存の文書を手放す前の答え::保存せずに閉じる,
            MessageDialogResult::Custom(文言) if 文言 == 保存して閉じる文言 => 未保存の文書を手放す前の答え::保存して閉じる,
            MessageDialogResult::Custom(文言) if 文言 == 保存せずに閉じる文言 => 未保存の文書を手放す前の答え::保存せずに閉じる,
            _ => 未保存の文書を手放す前の答え::キャンセル,
        }
    }

    // 開けなかった・保存できなかった理由を利用者へ知らせる。決めた保存先を使う起動では画面を出さず、呼び出し側が結果で受け取る。
    pub(crate) fn 失敗を知らせる(&self, 失敗: &impl Display) {
        if let Self::OS標準の画面で選ぶ = self {
            MessageDialog::new()
                .set_level(MessageLevel::Error)
                .set_title("文書の操作に失敗した")
                .set_description(失敗.to_string())
                .set_buttons(MessageButtons::Ok)
                .show();
        }
    }

    // 拡張子で絞り込んだ OS 標準のファイルの選択の画面。
    fn 絞り込んだ画面(拡張子: 文書の拡張子) -> FileDialog {
        FileDialog::new().add_filter(ファイルの種類の名前, &[拡張子.点を除いた表記()])
    }
}
