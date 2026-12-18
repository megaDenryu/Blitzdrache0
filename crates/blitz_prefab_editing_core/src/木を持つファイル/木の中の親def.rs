//! @proof @contract 木の中の親: 木の操作の求めが、物を置くか動かす先の親を、木を持つファイルの種類を知らずに指す値。区切りの根か、ゲームオブジェクトかのどちらかである。

use blitz_design::{MValueObject, M不変Data};

use crate::ゲームオブジェクトの識別子;

/// @proof @purpose 木の中の親とは、木を持つファイルの中で子を置く先を、区切りの根(区切りの鍵)か、ゲームオブジェクトの識別子で指す値のことである。シーンのファイルではどの区切りの根も識別子0なので、区切りの根は鍵で指す。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum 木の中の親<鍵> {
    区切りの根(鍵),
    ゲームオブジェクト(ゲームオブジェクトの識別子),
}

impl<鍵: M不変Data> M不変Data for 木の中の親<鍵> {}
impl<鍵: MValueObject> MValueObject for 木の中の親<鍵> {}
