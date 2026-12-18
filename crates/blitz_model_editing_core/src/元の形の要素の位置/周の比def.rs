//! @explain @contract 周の比: 円柱の周と球の経度の上の位置を、一周を1とした0以上1未満の既約分数で表した値。

use std::f32::consts::TAU;

use blitz_design::{MValueObject, M不変Data};
use blitz_math::ラジアン;

use crate::{周の分割数, 既約分数};

/// @proof @contract @purpose 周の比とは、円柱の周と球の経度の上の位置を、+X の向きを0とし、+Y の側から見て反時計回り(+X から −Z の向きへ回る向き)に一周を1とした、0以上1未満の既約分数で表したもののことである。
/// 一周した1の位置は0と同じ場所なので、0にそろえる。同じ場所の頂点が分割数によらず同じ識別子を保つためである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct 周の比(既約分数);

impl M不変Data for 周の比 {}
impl MValueObject for 周の比 {}

impl 周の比 {
    /// @contract @explain 0以上1以下の既約分数から作る。1は0にそろえる。
    pub fn from既約分数(比: 既約分数) -> Self {
        if 比 == 既約分数::値1 { Self(既約分数::値0) } else { Self(比) }
    }

    /// @contract @explain 0以上1未満の既約分数としての値。
    pub fn 既約分数(&self) -> 既約分数 {
        self.0
    }

    // @explain @contract 周を分割数で分けた目盛り(0から分割数まで)の位置。分割数番目の目盛り(一周した位置)は0にそろう。
    pub(crate) fn from目盛り(目盛り: u8, 分割数: 周の分割数) -> Self {
        Self::from既約分数(分割数.calc目盛りの比(目盛り))
    }

    // @explain +X の向きから回った角度。
    pub(crate) fn to角度(self) -> ラジアン {
        ラジアン::new(TAU * f32::from(self.0.分子()) / f32::from(self.0.分母()))
    }

    // @proof @contract @explain 自分が、一方と他方を結ぶ短い方の弧(長さが半周より短い弧)の上(端を含む)にあるか。一方と他方が等しければ、その位置に等しいときだけ上にある。ちょうど半周離れた2つの位置の弧は1つに決まらないので、どちらの弧の上にもないとする(周の分割数は3以上なので、辺の弧は3分の1周以下であり、この場合は起きない)。
    pub(crate) fn 短い弧の上にあるか(self, 一方: Self, 他方: Self) -> bool {
        // @explain @contract 3つの分母の積を共通の分母にし、整数の目盛りで比べる。分母は64以下なので、積は u32 に収まる。
        let 分母list = [self.0.分母(), 一方.0.分母(), 他方.0.分母()].map(u32::from);
        let 一周 = 分母list[0] * 分母list[1] * 分母list[2];
        let 目盛り = |比: Self| u32::from(比.0.分子()) * (一周 / u32::from(比.0.分母()));
        let (自分, 一方, 他方) = (目盛り(self), 目盛り(一方), 目盛り(他方));
        let 正の向きに回った量 = |始まり: u32, 終わり: u32| (終わり + 一周 - 始まり) % 一周;
        let 一方から他方までの量 = 正の向きに回った量(一方, 他方);
        if 一方から他方までの量 * 2 < 一周 {
            正の向きに回った量(一方, 自分) <= 一方から他方までの量
        } else if 一方から他方までの量 * 2 > 一周 {
            正の向きに回った量(自分, 一方) <= 一周 - 一方から他方までの量
        } else {
            false
        }
    }
}
