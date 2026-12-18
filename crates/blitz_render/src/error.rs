//! @explain @see @contract blitz_render 全体で使う型付きエラー。層ごとの失敗の型と、それらを1つにまとめる`レンダラーError`の定義を置く。
//! 参照: `.claude/規約/コード/型と誤り.md` の「エラー・パニック」。Vulkanの実行時失敗は握り潰さずここへ集約し、呼び出し元へ `?` で伝播する。

mod cascade;
mod cloth;
mod conversions;
mod sky;
#[path = "error/uiテクスチャの一部の書き換え.rs"]
mod uiテクスチャの一部の書き換え;
#[path = "error/ウインドウの描画先error.rs"]
mod ウインドウの描画先error;
#[path = "error/シーンの差し替え.rs"]
mod シーンの差し替え;
#[path = "error/テクスチャ形式error.rs"]
mod テクスチャ形式error;
#[path = "error/デバイス要件error.rs"]
pub(crate) mod デバイス要件error;
#[path = "error/パイプライン台帳error.rs"]
mod パイプライン台帳error;
#[path = "error/フレーム入力不一致error.rs"]
mod フレーム入力不一致error;
#[path = "error/レンダラーerror.rs"]
mod レンダラーerror;
#[path = "error/描き方の変更error.rs"]
mod 描き方の変更error;
#[path = "error/描画束の追加error.rs"]
mod 描画束の追加error;
#[path = "error/材質資源表error.rs"]
mod 材質資源表error;
#[path = "error/照明問い合わせの梱包error.rs"]
mod 照明問い合わせの梱包error;
#[path = "error/生成要求不一致error.rs"]
mod 生成要求不一致error;
#[path = "error/編集する画像の書き換え.rs"]
mod 編集する画像の書き換え;
#[path = "error/視点ごとの描画資源error.rs"]
mod 視点ごとの描画資源error;
#[cfg(feature = "重ね描き")]
#[path = "error/重ね描きerror.rs"]
mod 重ね描きerror;
#[path = "error/重みの画像の書き換え.rs"]
mod 重みの画像の書き換え;
#[path = "error/頂点の書き換え.rs"]
mod 頂点の書き換え;

pub use cascade::{多段Error, 多段の計算Error, 多段設定の生成Error};
pub use cloth::布Error;
pub use sky::空Error;
pub use uiテクスチャの一部の書き換え::UIテクスチャの一部の書き換えError;
pub use ウインドウの描画先error::ウインドウの描画先Error;
pub use シーンの差し替え::シーンの差し替えError;
pub use テクスチャ形式error::テクスチャ形式Error;
pub use デバイス要件error::{ディスクリプタ索引機能項目, デバイス要件Error};
pub use パイプライン台帳error::パイプライン台帳Error;
pub use フレーム入力不一致error::フレーム入力不一致Error;
pub use レンダラーerror::レンダラーError;
pub use 描き方の変更error::描き方の変更Error;
pub use 描画束の追加error::描画束の追加Error;
pub use 材質資源表error::材質資源表Error;
pub use 照明問い合わせの梱包error::照明問い合わせの梱包Error;
pub use 生成要求不一致error::生成要求不一致Error;
pub use 編集する画像の書き換え::編集する画像の書き換えError;
pub use 視点ごとの描画資源error::視点ごとの描画資源Error;
#[cfg(feature = "重ね描き")]
pub use 重ね描きerror::重ね描きError;
pub use 重みの画像の書き換え::重みの画像の書き換えError;
pub use 頂点の書き換え::頂点の書き換えError;
