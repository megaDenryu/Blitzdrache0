//! エディターの起動の仕方: 起動の引数から、ウィンドウ、画面なしのゲートウェイ、開発用のDLLの確認を区別する。
//!
//! 引数の語を英字にするのは、`cargo xtask editor-web-check` が渡す外部との約束だからである。xtask が持つ同じ語との一致は `cargo xtask conform` が確かめる。
//! ウィンドウを開く起動の引数は`起動の指定`が読み、この型は画面なしの語と、feature試遊のときの確認の語を先に振り分ける。
//! 参照: `_doc/設計/エディターのWeb配信基盤の第1段の実装の設計.md`「画面なしの起動(U3a)」。

use crate::画面なしの起動def::画面なしの起動の指定;
use crate::起動の指定def::{起動の指定, 起動の指定の読み込みError};

/// 画面なしの起動を選ぶ引数の語。続けてプロジェクト置き場を渡し、その後にポート番号を渡せる。
const 画面なしの語: &str = "--headless";
#[cfg(feature = "試遊")]
const 試遊の読み込みの確認の語: &str = "--playtest-load-check";

/// エディターの起動の仕方とは、ウィンドウ、画面なしのゲートウェイ、開発用のDLLの確認を区別する値のことである。
pub(crate) enum エディターの起動の仕方 {
    ウィンドウを開く(起動の指定),
    画面なしで動かす(画面なしの起動の指定),
    #[cfg(feature = "試遊")]
    試遊の読み込みを確認する,
}

impl エディターの起動の仕方 {
    pub(crate) fn ログの起動の種類(&self) -> Option<blitz_log::ログの起動Kind> {
        use blitz_log::ログの起動Kind;
        match self {
            #[cfg(feature = "試遊")]
            Self::試遊の読み込みを確認する => None,
            Self::画面なしで動かす(_) => Some(ログの起動Kind::画面なし),
            Self::ウィンドウを開く(指定) => Some(match 指定 {
                起動の指定::編集する => ログの起動Kind::編集,
                起動の指定::画面を自動テストする(_, _) => ログの起動Kind::画面の自動テスト,
                起動の指定::シーンビュー4つのGPU時間を計測する(_, _) => ログの起動Kind::GPU時間の計測,
            }),
        }
    }

    /// 実行ファイルの名前を除いた起動の引数を読む。試遊の確認と画面なしの起動を先に区別し、残りは起動の指定へ渡す。
    pub(crate) fn try_from起動の引数(引数: impl IntoIterator<Item = String>) -> Result<Self, 起動の指定の読み込みError> {
        let mut 引数 = 引数.into_iter().peekable();
        #[cfg(feature = "試遊")]
        if 引数.next_if(|語| 語 == 試遊の読み込みの確認の語).is_some() {
            return match 引数.next() {
                Some(余り) => Err(起動の指定の読み込みError::試遊の読み込みの確認の余分な引数(余り)),
                None => Ok(Self::試遊の読み込みを確認する),
            };
        }
        if 引数.next_if(|語| 語 == 画面なしの語).is_some() {
            return 画面なしの起動の指定::try_from語の後の引数(引数).map(Self::画面なしで動かす);
        }
        起動の指定::try_from起動の引数(引数).map(Self::ウィンドウを開く)
    }
}
