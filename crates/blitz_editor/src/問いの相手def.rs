//! @explain 問いの相手: 外で書き換えられていたために断られた保存の問いが、どのファイルの問いか。開いているファイルの管理が持つファイルは、シーンのファイルを含めて識別子で指す。

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_core::開いている編集ファイルの識別子;

/// @proof 問いの相手とは、断られた保存の問いが指す、開いているファイルの管理が持つファイルの識別子のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum 問いの相手 {
    /// @explain 借りた開いているファイルの管理にある、識別子のファイル(シーンのファイルを含む)。
    パネルのファイル(開いている編集ファイルの識別子),
}

impl M不変Data for 問いの相手 {}
impl MValueObject for 問いの相手 {}
