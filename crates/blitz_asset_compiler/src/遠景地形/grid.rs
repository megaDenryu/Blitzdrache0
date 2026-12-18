//! @explain 高さ場を25メートル刻みの粗い格子として参照する器。

use blitz_engine::高さ場::{格子点の添字, 高さ場, 高さ場諸元};
use blitz_math::メートル;

use super::error::遠景のコンパイルError;
use super::粗い格子の寸法::{try_to細分数の実数, try_セルの一辺の細分点の数, 粗い格子の刻み幅, 細分数};
use super::粗い格子点の添字def::粗い格子点の添字;

/// @purpose 刻みの一致を確認するときに見逃す差。格子間隔を単精度で持ったことによる丸めだけを吸収する幅である。
const 刻みの許容差: f32 = 1.0e-6;

pub(super) struct 遠景格子 {
    高さ場: 高さ場,
    pub(super) 東セル数: u32,
    pub(super) 南セル数: u32,
}

impl 遠景格子 {
    pub(super) fn try_from高さ場(高さ場: 高さ場) -> Result<Self, 遠景のコンパイルError> {
        let 諸元 = 高さ場.諸元();
        let 東区間 = 諸元.東方向の格子点数() - 1;
        let 南区間 = 諸元.南方向の格子点数() - 1;
        let 刻み差 = 諸元.格子間隔() * try_to細分数の実数()? - 粗い格子の刻み幅();
        let 許容の上 = メートル::new(刻みの許容差);
        let 許容の下 = メートル::new(-刻みの許容差);
        if !東区間.is_multiple_of(細分数) || !南区間.is_multiple_of(細分数) || 刻み差 > 許容の上 || 刻み差 < 許容の下 {
            return Err(遠景のコンパイルError::格子寸法不一致);
        }
        Ok(Self {
            高さ場,
            東セル数: 東区間 / 細分数,
            南セル数: 南区間 / 細分数,
        })
    }

    pub(super) fn 諸元(&self) -> 高さ場諸元 {
        self.高さ場.諸元()
    }

    /// @explain @purpose セル1つ分の細分点が東方向に並ぶ行。長さは細分数に1を足した数である。
    ///
    /// 行ごとにまとめて取り出すのは、標本1つずつに添字を組み立て直すのをやめるためである。走査は数千万の標本に及び、
    /// 標本ごとの添字の掛け算と範囲検査がそのまま数千万回になる。
    pub(super) fn try_セルの細かい高さの行(&self, セル: 粗い格子点の添字, 細南: u32) -> Result<&[メートル], 遠景のコンパイルError> {
        let 東の先頭 = セル.東添字().checked_mul(細分数).ok_or(遠景のコンパイルError::格子添字表現不能)?;
        let 先頭 = 細南.checked_mul(self.諸元().東方向の格子点数()).and_then(|行の先頭| 行の先頭.checked_add(東の先頭)).ok_or(遠景のコンパイルError::格子添字表現不能)?;
        let 先頭 = usize::try_from(先頭).map_err(|_| 遠景のコンパイルError::格子添字表現不能)?;
        let 終端 = 先頭.checked_add(try_セルの一辺の細分点の数()?).ok_or(遠景のコンパイルError::格子添字表現不能)?;
        self.高さ場.高さ一覧().get(先頭..終端).ok_or(遠景のコンパイルError::細分点の行を取り出せない)
    }

    /// @explain 粗い格子の格子点の高さ。粗い格子の頂点は、細かい格子を細分数ごとに間引いた点そのものである。
    pub(super) fn try_粗い高さ(&self, 添字: 粗い格子点の添字) -> Result<メートル, 遠景のコンパイルError> {
        let 細東 = 添字.東添字().checked_mul(細分数).ok_or(遠景のコンパイルError::格子添字表現不能)?;
        let 細南 = 添字.南添字().checked_mul(細分数).ok_or(遠景のコンパイルError::格子添字表現不能)?;
        Ok(self.高さ場.try_格子点の高さ(格子点の添字::default().with東添字(細東).with南添字(細南))?)
    }

    pub(super) fn try_頂点添字(&self, 格子点: 粗い格子点の添字) -> Result<usize, 遠景のコンパイルError> {
        let 幅 = self.東セル数 + 1;
        let 添字 = 格子点.南添字().checked_mul(幅).and_then(|先頭| 先頭.checked_add(格子点.東添字())).ok_or(遠景のコンパイルError::格子添字表現不能)?;
        usize::try_from(添字).map_err(|_| 遠景のコンパイルError::格子添字表現不能)
    }

    pub(super) fn try_頂点数(&self) -> Result<usize, 遠景のコンパイルError> {
        Ok(self.try_頂点添字(粗い格子点の添字::default().with東添字(self.東セル数).with南添字(self.南セル数))? + 1)
    }
}
