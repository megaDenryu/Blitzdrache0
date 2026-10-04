//! 天空配線がその描画へ出す見え方の描画入力(ライティング・空・大気・遠方環境・露出・自動露出の経過秒)の型。
//! 値を集めるのは天空配線の`この描画の見え方を集める`(`wiring.rs`)であり、このファイルは値の形だけを持つ。
//!
//! 視点一覧を持たないのは、視点一覧の出どころが天空配線でなくフレーム視点だからである。描画入力の組み立ては、
//! 視点一覧を作って最初の描画機会の構成の報告を出した後に`この描画の見え方を集める`を呼び、報告が露出倍率の失敗より前に出る順序を保つ。
//! 露出と経過秒を単位の型で持ち、生値へ戻すのはフレーム描画入力を組む1箇所である。
//! 参照: `_doc/設計/ネイティブ版エディター基盤.md`「残りの作業」

use blitz_appearance::露出倍率;
use blitz_math::秒;
use blitz_render::atmosphere_lut_input::大気のベイク済み画像の入力;
use blitz_render::distant_environment::遠方環境の入力;
use blitz_render::{ライティング入力, 空入力};

/// その描画の見え方の描画入力。呼び出し元がフレーム描画入力の同名の欄へ移す。
pub(in crate::app) struct フレームの見え方の描画入力 {
    pub(in crate::app) ライティング: ライティング入力,
    pub(in crate::app) 空: Option<空入力>,
    pub(in crate::app) 大気: Option<大気のベイク済み画像の入力>,
    pub(in crate::app) 遠方環境: Option<遠方環境の入力>,
    pub(in crate::app) 露出: 露出倍率,
    pub(in crate::app) 自動露出の経過秒: 秒,
}
