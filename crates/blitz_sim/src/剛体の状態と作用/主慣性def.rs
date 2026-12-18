//! @explain @contract @see 主慣性と主軸: 重心まわりの慣性を対角化したときの3つの正の固有値と、その固有ベクトルが張る座標系の回転(判断4)。
//! 生成が正値と三角不等式(どの2つの和も残りの1つ以上。等号は平面に分布した質量)を検査し、逆主慣性と局所の慣性テンソルと逆慣性テンソルを1度だけ導いて保持する。
//! 任意の対称3×3行列を対角化する仕事は制作時(Issue #19)に置き、実行時の型は対角化済みだけを受ける。
//! 参照: `_doc/設計/剛体の状態と接触.md`「判断4」。

use blitz_math::{キログラム平方メートル, 逆キログラム平方メートル};

use super::主慣性の生成error::主慣性の生成Error;
use super::質量特性の生成error::質量特性の生成Error;

/// @contract 主慣性の3値。第一から第三の順は主軸の回転の第一軸から第三軸に対応する。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 主慣性 {
    第一: キログラム平方メートル,
    第二: キログラム平方メートル,
    第三: キログラム平方メートル,
}

impl blitz_design::M不変Data for 主慣性 {}

impl 主慣性 {
    /// @contract 非有限の成分を軸番号付きで拒む。正値と三角不等式は主慣性と主軸の生成時に検査する。
    pub fn try_new(第一: キログラム平方メートル, 第二: キログラム平方メートル, 第三: キログラム平方メートル) -> Result<Self, 主慣性の生成Error> {
        for (軸番号, 値) in [(1u8, 第一), (2, 第二), (3, 第三)] {
            if !値.値().is_finite() {
                return Err(主慣性の生成Error::非有限成分 { 軸番号, 値 });
            }
        }
        Ok(Self { 第一, 第二, 第三 })
    }

    pub fn 第一(&self) -> キログラム平方メートル {
        self.第一
    }

    pub fn 第二(&self) -> キログラム平方メートル {
        self.第二
    }

    pub fn 第三(&self) -> キログラム平方メートル {
        self.第三
    }

    // @explain 正値と三角不等式を検査し、逆主慣性を導く。
    pub(super) fn try_calc逆主慣性(&self) -> Result<[逆キログラム平方メートル; 3], 質量特性の生成Error> {
        for (軸番号, 値) in [(1u8, self.第一), (2, self.第二), (3, self.第三)] {
            if 値.値() <= 0.0 {
                return Err(質量特性の生成Error::主慣性が正でない { 軸番号, 値 });
            }
        }
        let [a, b, c] = self.成分一覧().map(|値| 値.値());
        if a + b < c || b + c < a || c + a < b {
            return Err(質量特性の生成Error::主慣性が三角不等式を破る {
                第一: self.第一,
                第二: self.第二,
                第三: self.第三,
            });
        }
        Ok([self.第一.try_逆慣性()?, self.第二.try_逆慣性()?, self.第三.try_逆慣性()?])
    }

    pub fn 成分一覧(&self) -> [キログラム平方メートル; 3] {
        [self.第一, self.第二, self.第三]
    }
}
