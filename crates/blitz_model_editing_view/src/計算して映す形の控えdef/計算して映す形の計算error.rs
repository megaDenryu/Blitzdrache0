//! @explain @purpose 計算して映す形の計算Error: 計算して映す形(強さを仮に変えた形・シェイプキーを外した形・シェイプキーを1つだけ当てた形)を、ファイルを変えずに計算できなかった理由。
//! 層6が、お知らせ欄の失敗のお知らせにする。そのあいだ、シーンビューは保存した強さの形(今の確定形)を映す。

use blitz_design::{MValueObject, M不変Data};
use blitz_model_editing_core::{形のコマンドの仮の適用Error, 形のコマンドの確認Error};

/// @explain 計算して映す形の計算Errorとは、強さを仮に変えた形、シェイプキーを外した形、またはシェイプキーを1つだけ当てた形を、ファイルを変えずに計算できなかった理由のことである。
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum 計算して映す形の計算Error {
    #[error("ドラッグ中の強さを仮に変えた形を計算できなかった({0})")]
    強さを仮に変えられない(形のコマンドの仮の適用Error),
    #[error("シェイプキーを外して比べる形を計算できなかった({0})")]
    シェイプキーを外せない(形のコマンドの確認Error),
    #[error("編集するシェイプキーだけを当てた形を計算できなかった({0})")]
    シェイプキーを1つだけ当てられない(形のコマンドの確認Error),
}

impl M不変Data for 計算して映す形の計算Error {}
impl MValueObject for 計算して映す形の計算Error {}
