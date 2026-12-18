//! @explain @contract @purpose CLI引数の解析で返す型付きエラー。引数の領域ごとの失敗は入れ子の列挙が持ち、この列挙はそれを包む。
//!
//! 領域の列挙は、その領域の引数の解析の関数だけが返す。この列挙へ包むのは、組み合わせの検査を含む解析の入口と、`起動Error`へ渡る入口だけである。`cli`の外にも領域の列挙をそのまま返す関数(段差走査の組み立てなど)があり、呼び手が必要なら包む。
//! 領域の列挙を包む選択肢は`transparent`であり、`Display`と`source()`は中の列挙のものになる。
//!
//! 直接持つ2つの選択肢は、引数そのものは読めたが世界の宣言と組み合わせられない場合を表す。
//! - `局所可視性補正に深度プリパスが必要`: 局所可視性補正は深度プリパスが書いた深度を読むため、プリパスを積まない指定と重ねると1画素も効かない絵になる。
//! - `時間再構成に後処理が必要`: 時間再構成の結果はHDR中間画像へ書くため、ポスト処理を組まない構成では書き先が無い。無言で使わない側へ落とすと、地形世界を`--no-post`で開いた実行だけ絵の作り方が黙って変わる。

use thiserror::Error;

#[path = "起動引数の解析error/ストリーミングの指定の解析error.rs"]
mod ストリーミングの指定の解析error;
#[path = "起動引数の解析error/パスの指定の解析error.rs"]
mod パスの指定の解析error;
#[path = "起動引数の解析error/実行の指定の解析error.rs"]
mod 実行の指定の解析error;
#[path = "起動引数の解析error/布の参照比較の指定の解析error.rs"]
mod 布の参照比較の指定の解析error;
#[path = "起動引数の解析error/描画の指定の解析error.rs"]
mod 描画の指定の解析error;
#[path = "起動引数の解析error/時刻と配置の指定の解析error.rs"]
mod 時刻と配置の指定の解析error;
#[path = "起動引数の解析error/検収の指定の解析error.rs"]
mod 検収の指定の解析error;

pub(crate) use ストリーミングの指定の解析error::ストリーミングの指定の解析Error;
pub(crate) use パスの指定の解析error::パスの指定の解析Error;
pub(crate) use 実行の指定の解析error::実行の指定の解析Error;
pub(crate) use 布の参照比較の指定の解析error::布の参照比較の指定の解析Error;
pub(crate) use 描画の指定の解析error::描画の指定の解析Error;
pub(crate) use 時刻と配置の指定の解析error::時刻と配置の指定の解析Error;
pub(crate) use 検収の指定の解析error::検収の指定の解析Error;

#[derive(Debug, Error)]
pub(crate) enum 起動引数の解析Error {
    #[error(transparent)]
    実行の指定(#[from] 実行の指定の解析Error),
    #[error(transparent)]
    パスの指定(#[from] パスの指定の解析Error),
    #[error(transparent)]
    描画の指定(#[from] 描画の指定の解析Error),
    #[error(transparent)]
    時刻と配置の指定(#[from] 時刻と配置の指定の解析Error),
    #[error(transparent)]
    ストリーミングの指定(#[from] ストリーミングの指定の解析Error),
    #[error(transparent)]
    布の参照比較の指定(#[from] 布の参照比較の指定の解析Error),
    #[error(transparent)]
    検収の指定(#[from] 検収の指定の解析Error),
    #[error("局所可視性補正を宣言した世界へ--depth-prepass noneを指定した。この組み合わせでは深度が消去値のままになり、局所可視性補正が1画素も効かない")]
    局所可視性補正に深度プリパスが必要,
    #[error("時間再構成を宣言した世界へ--no-postを指定した。この組み合わせでは再構成の結果を書くHDR中間画像が無い。--no-taaを重ねて時間再構成を切ること")]
    時間再構成に後処理が必要,
}
