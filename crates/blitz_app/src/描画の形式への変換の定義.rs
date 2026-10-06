//! 描画の形式への変換。エンジンのシーンデータを、レンダラーの描画シーン素材と、アプリの台帳が受け取る登録(可視判定の材料とプリミティブ描画項目)へ写す。
//! カタログ・ファイルの読み込み・起動引数の解釈・起動時シーンに固有の決まり(束の番号・スキンと布を付ける描画対象)は、この部分木の外のアプリが持つ。
//! この部分木はblitz_engine・blitz_math・blitz_render・thiserrorだけを知る。エディターがゲームと同じ変換の関数を呼べるよう、後でこの部分木を中身を変えずに描画の形式への変換のクレートへ移すためである。
//!
//! 走査と束の描画入力は`render_input`が、エンジンの形状・テクスチャ・材質の写しは`convert`が、シーンの外から要る材料は`conversion_materials`と`surface_layer_tiles`が、
//! 描画対象の並べ方は`draw_object_layout`・`draw_object_order`・`object_count`が、可視判定へ渡す登録は`群可視材料の登録の定義`が持つ。
//! 参照: `_doc/設計/ネイティブ版エディター基盤.md`「判断15」

#[path = "描画の形式への変換の定義/conversion_materials.rs"]
mod conversion_materials;
#[path = "描画の形式への変換の定義/convert.rs"]
mod convert;
#[path = "描画の形式への変換の定義/draw_object_layout.rs"]
mod draw_object_layout;
#[path = "描画の形式への変換の定義/draw_object_order.rs"]
mod draw_object_order;
#[path = "描画の形式への変換の定義/object_count.rs"]
mod object_count;
#[path = "描画の形式への変換の定義/render_input.rs"]
mod render_input;
#[cfg(test)]
#[path = "描画の形式への変換の定義/storage_byte_agreement_tests.rs"]
mod storage_byte_agreement_tests;
#[path = "描画の形式への変換の定義/surface_layer_tiles.rs"]
mod surface_layer_tiles;
#[path = "描画の形式への変換の定義/群可視材料の登録の定義.rs"]
mod 群可視材料の登録の定義;
// 変換の試験が共有する材料。この部分木はまだ実行ファイルのクレートの中にあり、試験でないビルドに使う者がいないため、宣言を試験のビルドに限る。描画の形式への変換のクレートへ移すとき、アプリの試験が読めるよう、この条件をフィーチャーで広げる。
#[cfg(test)]
#[path = "描画の形式への変換の定義/変換の試験の材料.rs"]
pub mod 変換の試験の材料;

pub use conversion_materials::シーンを描画入力へ写す材料;
pub use draw_object_layout::描画対象の並べ方;
pub use draw_object_order::描画対象の走査順;
pub use object_count::描画対象数;
pub use render_input::{シーンを束の描画入力へ変換する, 描画入力エラー, 束の描画入力, 束の登録一式};
pub use surface_layer_tiles::地表の層のタイル一式;
pub use 群可視材料の登録の定義::群可視材料の登録;
