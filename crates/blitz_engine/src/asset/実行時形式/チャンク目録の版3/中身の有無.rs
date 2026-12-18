//! @contract チャンク目録の項目が中身を持つかを書く1バイトの値。書く側と読む側がこの2つの定数だけを使う。

pub(super) const 無し: u8 = 0;
pub(super) const 有り: u8 = 1;
