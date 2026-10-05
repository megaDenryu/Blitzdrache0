//! eguiの描画をUI描画データとUIテクスチャの更新へ変換する処理と、その基準値の試験。

#[path = "ui描画/mesh_convert.rs"]
mod mesh_convert;
#[path = "ui描画/scissor_convert.rs"]
mod scissor_convert;
#[path = "ui描画/texture_id_map.rs"]
mod texture_id_map;
#[path = "ui描画/texture_mirror.rs"]
mod texture_mirror;
#[path = "ui描画/texture_sync.rs"]
pub(crate) mod texture_sync;
#[cfg(test)]
#[path = "ui描画/ui描画の変換の基準値の試験.rs"]
mod ui描画の変換の基準値の試験;
#[path = "ui描画/ui描画の変換器の定義.rs"]
pub(crate) mod ui描画の変換器の定義;
#[cfg(test)]
#[allow(clippy::unwrap_used)]
#[path = "ui描画/ui描画の試験の共通.rs"]
pub(crate) mod ui描画の試験の共通;
