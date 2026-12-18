//! @purpose @explain @see eguiの既定フォントはCJKグリフを含まないため、OSのフォントのディレクトリにある日本語フォントを読み込んで追加する。ゲームの画面と開発用の画面のラベルが日本語であり、これが無いと画面上で未収録文字の代替表示(白四角)になる。
//!
//! 候補のフォントの名前はパスの木で宣言し、ルートのOSのフォントのディレクトリはフォントを足す1回だけ問い合わせる(`_doc/設計/パスの宣言.md`)。

use std::sync::Arc;

use blitz_file::{絶対ディレクトリパス, 絶対ファイルパス};

blitz_file::パスの木! {
    /// @external @explain OSのフォントのディレクトリの中の、日本語のグリフを持つ候補のフォント。Windowsに同梱されるものを、読みたい順に並べる。
    日本語フォントの候補のパス {
        メイリオ: ファイル = "meiryo.ttc",
        /// @explain 游ゴシックの中太。
        游ゴシック: ファイル = "YuGothM.ttc",
        ビズユーディーゴシック: ファイル = "BIZ-UDGothicR.ttc",
        エムエスゴシック: ファイル = "msgothic.ttc",
    }
}

impl 日本語フォントの候補のパス {
    // @explain 読みたい順の候補。
    fn 読みたい順(&self) -> [&絶対ファイルパス; 4] {
        [self.メイリオ(), self.游ゴシック(), self.ビズユーディーゴシック(), self.エムエスゴシック()]
    }
}

/// @explain @contract 既定のフォント構成に日本語フォントを後置で追加する。候補が1つも読めない環境では既定構成のまま続行し、その旨をstderrへ表示する(無言の劣化にしない)。
pub(super) fn 日本語フォントを追加する(コンテキスト: &egui::Context) {
    let Some(フォントバイト列) = 候補フォントを読む() else {
        return;
    };

    let mut フォント定義 = egui::FontDefinitions::default();
    フォント定義.font_data.insert("japanese".to_string(), Arc::new(egui::FontData::from_owned(フォントバイト列)));
    for フォントファミリ in [egui::FontFamily::Proportional, egui::FontFamily::Monospace] {
        if let Some(一覧) = フォント定義.families.get_mut(&フォントファミリ) {
            一覧.push("japanese".to_string());
        }
    }
    コンテキスト.set_fonts(フォント定義);
}

// @explain 読めなかったときは、その理由をstderrへ表示してから無いと答える。
fn 候補フォントを読む() -> Option<Vec<u8>> {
    let フォントのディレクトリ = match 絶対ディレクトリパス::try_osのフォントのディレクトリ() {
        Ok(ディレクトリ) => ディレクトリ,
        Err(理由) => {
            eprintln!("[画面へ重ねるui] {理由}。日本語ラベルは代替表示になる");
            return None;
        }
    };
    let 候補 = 日本語フォントの候補のパス::ルートから組み立てる(フォントのディレクトリ);
    let 読めたもの = 候補.読みたい順().into_iter().find_map(|フォント| フォント.try_readバイト列().ok());
    if 読めたもの.is_none() {
        eprintln!("[画面へ重ねるui] 日本語フォントが {} に見つからないため、日本語ラベルは代替表示になる", 候補.このディレクトリ());
    }
    読めたもの
}
