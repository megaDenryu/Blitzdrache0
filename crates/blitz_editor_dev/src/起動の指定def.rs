//! このモジュールは、開発用の実行ファイルだけが受ける3つの起動引数(シーンビュー4つのGPU時間の計測の引数と画面の自動テストの引数と再生の台本の引数)を見分け、その後の引数を解析する。計測の引数の後には計測フォルダーを受け、画面の自動テストの引数の後には通しの自動テストフォルダーと、省略できる描く回数を受ける。再生の台本の引数の後には、プロジェクトのフォルダーと世界のファイルと台本のファイルを受ける(`再生の台本の起動の指定`)。
//! 引数の語を英字にするのは、`cargo xtask editor-four-views-gpu-time` と `cargo xtask editor-smoke` が渡す外部との約束であり、再生の台本の語は AI と人が本番の起動引数と並べて打つ外部との約束だからである。
//! 描く回数の既定はこのファイルの `既定の描く回数` の1か所が持ち、`cargo xtask editor-smoke` は語とフォルダーだけを渡す。回数のコピーを2か所に持つと、片方だけを直した食い違いが起きるためである。

#[path = "起動の指定def/画面の自動テストの計画def.rs"]
mod 画面の自動テストの計画def;
#[path = "起動の指定def/画面の自動テストの起動の指定def.rs"]
mod 画面の自動テストの起動の指定def;
#[path = "起動の指定def/再生の台本の引数のparse_error.rs"]
mod 再生の台本の引数のparse_error;
#[path = "起動の指定def/再生の台本の起動の指定def.rs"]
mod 再生の台本の起動の指定def;

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_core::ルートの生成Error;
use blitz_log::開発用の起動のログ名の先頭;
use thiserror::Error;

use crate::シーンビュー4つのgpu時間の計測def::計測フォルダー;
use crate::描く回数def::{描く回数, 描く回数の生成Error};
use crate::画面の自動テストdef::{シーンビュー4つの自動テストに要る描画の数, 通しの自動テストフォルダー};

pub(crate) use 画面の自動テストの計画def::画面の自動テストの計画;
pub(crate) use 画面の自動テストの起動の指定def::画面の自動テストの起動の指定;
pub(crate) use 再生の台本の起動の指定def::再生の台本の起動の指定;

const シーンビュー4つのGPU時間の計測の語: &str = "--four-views-gpu-time";
/// 画面の自動テストの語とは、画面の自動テストの起動を選ぶ引数 `--screen-check` を表す定数のことである。
const 画面の自動テストの語: &str = "--screen-check";
/// 再生の台本の語とは、再生の台本の起動を選ぶ引数 `--play-script` を表す定数のことである。
const 再生の台本の語: &str = "--play-script";
/// 画面の自動テストの語の後に描く回数が無いときの描く回数。起動から3分の1でカメラを倒し、その後に自動露出の収束を待つ時間(10秒)より長く描き続ける1200回に、性能の要求の自動テストを終えた後にシーンビュー4つの自動テストが使う描画の数を足した回数である。カメラを倒す描画は1200回の3分の1のまま動かない(`画面の自動テストの計画::カメラを倒す描画の番号`)。
const 既定の描く回数: 描く回数 = 描く回数::from定数(1200 + シーンビュー4つの自動テストに要る描画の数);

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum 開発用の起動Kind {
    シーンビュー4つのGPU時間の計測,
    画面の自動テスト,
    再生の台本,
}

impl M不変Data for 開発用の起動Kind {}
impl MValueObject for 開発用の起動Kind {}

// 最初の引数と照合する選択肢の配列、各選択肢の引数の文字列、ログ名の先頭を同じ対応から作る。
macro_rules! 開発用の起動Kindとログ名の先頭を定義する {
    ($( $選択肢:ident => ($語:ident, $先頭の文字列:literal) ),+ $(,)?) => {
        impl 開発用の起動Kind {
            pub(crate) fn from最初の引数(最初の引数: &str) -> Option<Self> {
                [$(Self::$選択肢),+].into_iter().find(|語| 語.文字列() == 最初の引数)
            }

            fn 文字列(self) -> &'static str {
                match self { $(Self::$選択肢 => $語),+ }
            }

            pub(crate) fn ログ名の先頭(self) -> 開発用の起動のログ名の先頭 {
                match self {
                    $(Self::$選択肢 => {
                        const ログ名の先頭: 開発用の起動のログ名の先頭 = 開発用の起動のログ名の先頭::from定数($先頭の文字列);
                        ログ名の先頭
                    }),+
                }
            }
        }
    };
}

開発用の起動Kindとログ名の先頭を定義する! {
    シーンビュー4つのGPU時間の計測 => (シーンビュー4つのGPU時間の計測の語, "GPU時間の計測"),
    画面の自動テスト => (画面の自動テストの語, "画面の自動テスト"),
    再生の台本 => (再生の台本の語, "再生の台本"),
}

/// 計測の引数のparseErrorとは、GPU時間の計測の語の後の引数を解析できなかった理由のことである。
#[derive(Debug, Error)]
pub(crate) enum 計測の引数のparseError {
    #[error("{シーンビュー4つのGPU時間の計測の語} の後に、計測がファイルを新しく作るフォルダーのディレクトリが無い")]
    計測フォルダーの引数が無い,
    #[error("計測フォルダーを作れない: {0}")]
    計測フォルダーを作れない(ルートの生成Error),
    #[error("計測フォルダーの後に余分な引数「{0}」を受け取った")]
    余分な引数(String),
}

pub(crate) fn try_parse計測の語の後の引数(mut 計測の語の後の引数: impl Iterator<Item = String>) -> Result<計測フォルダー, 計測の引数のparseError> {
    let フォルダー = match 計測の語の後の引数.next().map(計測フォルダー::from起動の引数) {
        None | Some(Err(ルートの生成Error::空である)) => return Err(計測の引数のparseError::計測フォルダーの引数が無い),
        Some(Err(理由)) => return Err(計測の引数のparseError::計測フォルダーを作れない(理由)),
        Some(Ok(フォルダー)) => フォルダー,
    };
    match 計測の語の後の引数.next() {
        Some(余分な引数) => Err(計測の引数のparseError::余分な引数(余分な引数)),
        None => Ok(フォルダー),
    }
}

/// 画面の自動テストの引数のparseErrorとは、画面の自動テストの語の後の引数を解析できなかった理由のことである。
#[derive(Debug, Error)]
pub(crate) enum 画面の自動テストの引数のparseError {
    #[error("{画面の自動テストの語} の後に、通しの自動テストがファイルを保存するフォルダーのディレクトリが無い")]
    通しの自動テストフォルダーが無い,
    #[error("通しの自動テストフォルダーを作れない: {0}")]
    通しの自動テストフォルダーを作れない(ルートの生成Error),
    #[error("{画面の自動テストの語} の後の「{0}」を描く回数として読めない")]
    描く回数を読めない(String),
    #[error(transparent)]
    描く回数が少ない(#[from] 描く回数の生成Error),
    #[error("描く回数の後に余分な引数「{0}」を受け取った")]
    余分な引数(String),
}

/// 画面の自動テストの語の後の引数を、通しの自動テストフォルダーと描く回数の順に解析する。描く回数が無ければ既定の描く回数で描く。
pub(crate) fn try_parse画面の自動テストの語の後の引数(mut 語の後の引数: impl Iterator<Item = String>) -> Result<画面の自動テストの起動の指定, 画面の自動テストの引数のparseError> {
    let フォルダー = match 語の後の引数.next().map(通しの自動テストフォルダー::from起動の引数) {
        None | Some(Err(ルートの生成Error::空である)) => return Err(画面の自動テストの引数のparseError::通しの自動テストフォルダーが無い),
        Some(Err(理由)) => return Err(画面の自動テストの引数のparseError::通しの自動テストフォルダーを作れない(理由)),
        Some(Ok(フォルダー)) => フォルダー,
    };
    let 計画 = 画面の自動テストの計画::from描く回数(try_parse描く回数の引数(語の後の引数.next())?);
    match 語の後の引数.next() {
        Some(余分な引数) => Err(画面の自動テストの引数のparseError::余分な引数(余分な引数)),
        None => Ok(画面の自動テストの起動の指定::from通しの自動テストフォルダーと計画(フォルダー, 計画)),
    }
}

// 通しの自動テストフォルダーの後の引数を描く回数として読む。引数が無ければ既定の描く回数であり、最小より少ない回数は拒む。
fn try_parse描く回数の引数(回数の引数: Option<String>) -> Result<描く回数, 画面の自動テストの引数のparseError> {
    let Some(回数の引数) = 回数の引数 else {
        return Ok(既定の描く回数);
    };
    let Ok(数) = 回数の引数.parse::<u32>() else {
        return Err(画面の自動テストの引数のparseError::描く回数を読めない(回数の引数));
    };
    Ok(描く回数::try_new(数)?)
}
