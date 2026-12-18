//! @purpose 回転のみを表す値オブジェクト。平行移動・スケールを持たない点で`変換`と区別する。

use std::fmt;
use std::marker::PhantomData;

use glam::Quat;

use super::space::空間;
pub(super) use super::クォータニオンの生成error::クォータニオンの生成Error;

/// @contract @coupled 読み戻した回転の長さが1から離れてよい幅。焼いたf32の丸めを受け入れ、明らかに壊れた値だけを拒む。`方向`の許容差と同じ考え方で置く。
const 単位長の許容差: f32 = 1.0e-3;

/// @explain `入力空間`から`出力空間`への回転(判断43: 数学DDD)。`変換`と対になる幻影型様式で、
/// 型が合うときのみTRS合成・スケルトン階層の乗算に使える。
#[repr(transparent)]
pub struct クォータニオン<入力空間, 出力空間> {
    内部: Quat,
    _入力: PhantomData<入力空間>,
    _出力: PhantomData<出力空間>,
}

impl<入力空間, 出力空間> クォータニオン<入力空間, 出力空間> {
    pub(crate) fn from内部(内部: Quat) -> Self {
        Self {
            内部, _入力: PhantomData, _出力: PhantomData
        }
    }

    pub(crate) fn 内部クォータニオン(&self) -> Quat {
        self.内部
    }
}

impl<入力空間: 空間, 出力空間: 空間> クォータニオン<入力空間, 出力空間> {
    /// @explain @contract x・y・z・w の順の配列から回転を生成する。正規化されていない入力はアセット読込時の浮動小数点誤差を
    /// 吸収するため正規化して受け入れる。非有限の成分と、長さがゼロに近い入力を型付きエラーで拒む
    /// (判断43: 検査付き生成)。非有限を先に拒むのは、非数では長さの比較が偽になって検査を素通りし、正規化しても非数が残るためである。
    pub fn try_from_xyzw配列(成分: [f32; 4]) -> Result<Self, クォータニオンの生成Error> {
        check成分がすべて有限(成分)?;
        let 内部 = Quat::from_array(成分);
        if 内部.length_squared() <= f32::EPSILON {
            return Err(クォータニオンの生成Error::長さがゼロ);
        }
        Ok(Self::from内部(内部.normalize()))
    }

    /// @explain @contract 長さがすでに1の x・y・z・w の順の配列から回転を作る。書き出した回転を読み戻すときに使い、正規化し直さないため、書き出す前と同じ値に戻る。
    /// 非有限の成分と、長さが1から離れた入力を型付きエラーで拒む。
    pub fn try_from単位長のxyzw配列(成分: [f32; 4]) -> Result<Self, クォータニオンの生成Error> {
        try_長さが1に近い内部クォータニオンを作る(成分, 単位長の許容差).map(Self::from内部)
    }

    /// @contract 長さが1から`許容差`の中にある x・y・z・w の順の配列から回転を作り、長さ1へ正規化して受け入れる。単位長を約束された値(GPUのバイト列の読み戻しなど)を、呼び出し側が決めた許容差で検査するときに使う。
    /// 非有限の成分と、長さが1から許容差を超えて離れた入力を型付きエラーで拒む。許容差は0より大きく1より小さい値であり、外れた値を渡すのは呼び出し側の誤りなので止める(1以上では長さ0が通って正規化が非数を作り、非数ではどの長さも通る)。
    pub fn try_from長さが1に近いxyzw配列(成分: [f32; 4], 許容差: f32) -> Result<Self, クォータニオンの生成Error> {
        assert!(許容差 > 0.0 && 許容差 < 1.0, "回転の長さの許容差は0より大きく1より小さくなければならない: {許容差}");
        try_長さが1に近い内部クォータニオンを作る(成分, 許容差).map(|内部| Self::from内部(内部.normalize()))
    }

    /// @explain 長さを1にそろえた回転。`合成する` は長さを1にそろえないので、単位の長さの回転を掛け続けて丸めで長さがずれた回転を、置く前にそろえるときに使う。
    /// 前提: 成分が有限で、長さが0でない。生成の入口が有限で長さが0でない回転だけを作り、単位の長さの回転どうしの積もこの前提を満たす。
    #[must_use]
    pub fn calc長さを1にそろえた回転(&self) -> Self {
        Self::from内部(self.内部.normalize())
    }

    /// @explain 球面線形補間。t=0で`self`、t=1で`他方`と一致する。
    #[must_use]
    pub fn slerp(&self, 他方: &Self, t: f32) -> Self {
        Self::from内部(self.内部.slerp(他方.内部, t))
    }

    /// @contract 境界向けの唯一の生値出口: x・y・z・wの順に並べた4成分。実行時形式への書き出しがこれを使う。
    /// 順を型の外へ出すのはこの1箇所だけであり、`try_from_xyzw配列`の配列の順と対になる。
    pub fn 境界用xyzw配列(&self) -> [f32; 4] {
        self.内部.to_array()
    }

    /// @contract 数値を変えずに、出力空間の型だけを付け替えた回転。2つの出力空間の軸がそろっている(原点だけが違う)と呼び手が知っているときにだけ使い、付け替えてよい理由は呼び手が持つ。
    pub fn as出力空間を付け替えた回転<新しい出力空間: 空間>(&self) -> クォータニオン<入力空間, 新しい出力空間> {
        クォータニオン::from内部(self.内部)
    }
}

impl<空間種: 空間> クォータニオン<空間種, 空間種> {
    pub fn 恒等() -> Self {
        Self::from内部(Quat::IDENTITY)
    }
}

impl<入力空間: 空間, 出力空間: 空間> クォータニオン<入力空間, 出力空間> {
    /// @explain 入力空間の3軸が出力空間の3軸と一致する回転(回してはいない)。剛体の主軸が重心局所の軸そのものであるとき等に使う。
    pub fn 軸が一致する回転() -> Self {
        Self::from内部(Quat::IDENTITY)
    }
}

// @purpose 4成分のどれかが非数か無限大なら拒む。非数は長さの比較が偽になって検査を素通りするため、長さを見る前に検査する。
fn check成分がすべて有限(成分: [f32; 4]) -> Result<(), クォータニオンの生成Error> {
    let [x, y, z, w] = 成分;
    if ![x, y, z, w].iter().all(|値| 値.is_finite()) {
        return Err(クォータニオンの生成Error::非有限成分 { x, y, z, w });
    }
    Ok(())
}

// @explain 有限で、長さが1から許容差の中にある4成分を、正規化せずに読む。許容差が1より小さいので、長さ0の入力は単位長でないとして拒まれる。
fn try_長さが1に近い内部クォータニオンを作る(成分: [f32; 4], 許容差: f32) -> Result<Quat, クォータニオンの生成Error> {
    check成分がすべて有限(成分)?;
    let 内部 = Quat::from_array(成分);
    let 長さ = 内部.length();
    if (長さ - 1.0).abs() > 許容差 {
        return Err(クォータニオンの生成Error::単位長でない { 長さ });
    }
    Ok(内部)
}

// @purpose 手動実装する理由: 幻影型パラメータにClone/Copy/PartialEq境界を要求しないため。
impl<入力空間, 出力空間> Clone for クォータニオン<入力空間, 出力空間> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<入力空間, 出力空間> Copy for クォータニオン<入力空間, 出力空間> {}

impl<入力空間, 出力空間> PartialEq for クォータニオン<入力空間, 出力空間> {
    fn eq(&self, other: &Self) -> bool {
        self.内部 == other.内部
    }
}

impl<入力空間, 出力空間> fmt::Debug for クォータニオン<入力空間, 出力空間> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("クォータニオン").field("内部", &self.内部).finish()
    }
}
