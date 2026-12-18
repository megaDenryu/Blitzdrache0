use blitz_design::{MValueObject, M不変Data};

use super::画像の寸法def::画像の寸法;
use super::画像の部分更新def::画像の書き込み位置;
use super::鏡像def::部分更新の書き込みError;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum UIテクスチャの更新の生成Error {
    /// @explain @contract まだ登録されていないUIテクスチャの識別子へ、位置を指定した部分更新の差分が渡された。この生成処理では、登録していない画像の一部だけを書き換えることはできない。
    #[error("元の画像が無いUIテクスチャ{識別子:?}へ、位置({位置})の部分更新が来た")]
    元の画像が無い部分更新 {
        識別子: blitz_render::UIテクスチャID,
        /// @explain 部分更新を書き込む画像内の位置(左上の角から横と縦へ数えた画素位置)。
        位置: 画像の書き込み位置,
    },
    #[error("UIテクスチャ{識別子:?}の元の画像(寸法{元の寸法})の外へ、位置({位置})・寸法{部分の寸法}の部分更新がはみ出す")]
    元の画像の外へはみ出す部分更新 {
        識別子: blitz_render::UIテクスチャID,
        /// @explain 部分更新を書き込む画像内の位置(左上の角から横と縦へ数えた画素位置)。
        位置: 画像の書き込み位置,
        /// @explain 部分更新で書き込む画像の寸法(横と縦の画素数)。
        部分の寸法: 画像の寸法,
        /// @explain 元の画像の寸法(横と縦の画素数)。
        元の寸法: 画像の寸法,
    },
    /// @explain 画素データのバイト長がレンダラーの素材の寸法と合わない。
    #[error("UIテクスチャ素材の生成に失敗した: {0}")]
    UIテクスチャ素材の生成失敗(#[from] blitz_render::UIテクスチャ素材の生成Error),
}

impl M不変Data for UIテクスチャの更新の生成Error {}
impl MValueObject for UIテクスチャの更新の生成Error {}

impl UIテクスチャの更新の生成Error {
    // @explain 鏡像が返した書き込みの失敗に、失敗した画像の識別子を足して、公開するエラーにする。
    pub(super) fn from部分更新の書き込みerror(識別子: blitz_render::UIテクスチャID, 原因: 部分更新の書き込みError) -> Self {
        match 原因 {
            部分更新の書き込みError::画像の外へはみ出す { 位置, 部分の寸法, 元の寸法 } => Self::元の画像の外へはみ出す部分更新 {
                識別子, 位置, 部分の寸法, 元の寸法
            },
        }
    }
}
