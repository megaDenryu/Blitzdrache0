//! blitz_render 全体で使う型付きエラー。層ごとの失敗の型と、それらを畳む`レンダラーエラー`の置き場所をまとめる。
//! 参照: CLAUDE.md「エラー・パニック」。Vulkanの実行時失敗は握り潰さずここへ集約し、呼び出し元へ `?` で伝播する。

mod cascade;
mod cloth;
mod conversions;
pub(crate) mod device_requirement;
mod frame_input_mismatch;
mod generate_request;
mod lighting_query;
mod material_table;
mod pipeline_ledger;
mod renderer_error;
mod sky;
mod texture_format;
#[path = "error/uiテクスチャの部分の書き換え.rs"]
mod uiテクスチャの部分の書き換え;
#[path = "error/シーンの差し替え.rs"]
mod シーンの差し替え;
#[path = "error/重ね描きの失敗.rs"]
mod 重ね描きの失敗;
#[path = "error/重みの画像の書き換え.rs"]
mod 重みの画像の書き換え;
#[path = "error/頂点の書き換え.rs"]
mod 頂点の書き換え;

pub use cascade::多段Error;
pub use cloth::布Error;
pub use device_requirement::{ディスクリプタ索引機能項目, デバイス要件Error};
pub use frame_input_mismatch::フレーム入力不一致Error;
pub use generate_request::生成要求不一致Error;
pub use lighting_query::照明問い合わせの梱包Error;
pub use material_table::材質資源表Error;
pub use pipeline_ledger::パイプライン台帳Error;
pub use renderer_error::レンダラーError;
pub use sky::空Error;
pub use texture_format::テクスチャ形式Error;
pub use uiテクスチャの部分の書き換え::UIテクスチャの部分の書き換えError;
pub use シーンの差し替え::シーンの書き換えError;
pub use 重ね描きの失敗::重ね描きError;
pub use 重みの画像の書き換え::重みの画像の書き換えError;
pub use 頂点の書き換え::頂点の書き換えError;
