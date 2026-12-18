//! @explain シェイプキーの列と次の識別子からシェイプキーの層を作れない理由。
use blitz_design::{MValueObject, M不変Data};

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum シェイプキーの層の生成Error {
    /// @contract 層にあるシェイプキーの番号が次の番号以上である。
    #[error("次に発行する番号がすべてのシェイプキーの番号より大きくなければならない")]
    次の番号を発行できない,
    #[error("同じ層に識別子が重複するシェイプキーがある")]
    識別子が重なる,
    #[error("同じ層に名前が重複するシェイプキーがある")]
    名前が重なる,
    #[error("足すシェイプキーの識別子が次に発行する識別子と違う")]
    次に足す識別子と違う,
    #[error("シェイプキーの識別子を発行しきった")]
    識別子を発行しきった,
    #[error("置き換えるシェイプキーが層にない")]
    置き換えるシェイプキーがない,
}
impl M不変Data for シェイプキーの層の生成Error {}
impl MValueObject for シェイプキーの層の生成Error {}
