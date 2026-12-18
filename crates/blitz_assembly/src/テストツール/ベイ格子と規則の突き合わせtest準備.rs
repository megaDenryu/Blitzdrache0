//! @explain @purpose ベイ格子から作った手順を、実データの骨格のカタログへ展開して配置表を得る関数。格子と規則の突き合わせのテストが使う。

#![cfg(test)]
#![allow(clippy::unwrap_used)]

use crate::テストツール::ベイ格子test準備::テストの役割ごとの部品の識別子;
use crate::ベイ格子;
use crate::展開器;
use crate::部品ごとの配置List;

use super::一間四方の骨格test準備::一間四方の骨格のカタログ;
use super::一間四方の骨格の規則test準備::原点の配置;

pub(crate) fn 格子を展開する(格子: &ベイ格子) -> 部品ごとの配置List {
    let 手順 = 格子.to組み立て手順(&テストの役割ごとの部品の識別子());
    展開器::fromカタログ(一間四方の骨格のカタログ()).try_手順を展開する(&手順, 原点の配置()).unwrap()
}
