//! @explain 外部の参照の中身Map: 呼び出し側が読んだ、外部の参照の中身の表。

use std::collections::BTreeMap;

use blitz_design::{MValueObject, M不変Data};

/// @explain 外部の参照の中身Mapとは、glTF に書かれた URI から、その URI が指すファイルの中身(バイト列)への表のことである。`.glb` と data: の URI だけのファイルでは、空のままでよい。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct 外部の参照の中身Map {
    中身map: BTreeMap<String, Vec<u8>>,
}

impl M不変Data for 外部の参照の中身Map {}
impl MValueObject for 外部の参照の中身Map {}

impl 外部の参照の中身Map {
    /// @explain 参照の中身を1つ足した表。同じ URI があれば置き換える。
    #[must_use]
    pub fn with参照の中身(mut self, 参照の表記: &str, 中身: Vec<u8>) -> Self {
        self.中身map.insert(参照の表記.to_owned(), 中身);
        self
    }

    pub(crate) fn 中身(&self, 参照の表記: &str) -> Option<&[u8]> {
        self.中身map.get(参照の表記).map(Vec::as_slice)
    }
}
