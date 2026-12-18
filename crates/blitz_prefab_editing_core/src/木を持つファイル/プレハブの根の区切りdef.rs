//! @proof @contract プレハブの根の区切り: プレハブの木の区切りを見分ける鍵。プレハブの区切りは根の1つだけなので、値は1つだけである。

use blitz_design::{MValueObject, M不変Data};

/// @proof プレハブの根の区切りとは、プレハブが木の一覧へ見せるただ1つの区切り(根から始まる木全体)を見分ける鍵のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct プレハブの根の区切り;

impl M不変Data for プレハブの根の区切り {}
impl MValueObject for プレハブの根の区切り {}
