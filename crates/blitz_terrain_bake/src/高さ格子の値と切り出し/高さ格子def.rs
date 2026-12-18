//! @explain @contract 高さ格子の実体。重なりを含む正方形の領域の標本を行優先(Zが外側、Xが内側)で保持し、格子添字での読み出しを提供する。
//! 格子添字は重なりの分だけ負の側へ伸びており、有効範囲は`-重なり幅`から`辺分割数 + 重なり幅`までである。

use blitz_math::メートル;

use super::高さ格子エラーdef::高さ格子エラー;
use super::高さ格子諸元def::高さ格子諸元;

/// @explain チャンク1つ分の重なりを含む正方形の領域の高さの標本を、諸元と組で持つ値。
#[derive(Debug, Clone, PartialEq)]
pub struct 高さ格子 {
    諸元: 高さ格子諸元,
    高さ一覧: Vec<メートル>,
}

impl 高さ格子 {
    /// @explain @contract 諸元と行優先の高さの一覧から作る。一覧の長さが諸元の標本数と合わないときは型付きエラーにする。高さの有限性は`メートル`が作る時点で保証する。
    pub fn try_new(諸元: 高さ格子諸元, 高さ一覧: Vec<メートル>) -> Result<Self, 高さ格子エラー> {
        let 期待 = 諸元.try_to_usizeの標本数()?;
        if 高さ一覧.len() != 期待 {
            return Err(高さ格子エラー::標本数不一致 { 期待, 実際: 高さ一覧.len() });
        }
        Ok(Self { 諸元, 高さ一覧 })
    }

    pub fn 諸元(&self) -> 高さ格子諸元 {
        self.諸元
    }

    /// @explain 行優先(Zが外側、Xが内側)に並べた高さメートルのスライスを返す。
    pub fn 高さ一覧(&self) -> &[メートル] {
        &self.高さ一覧
    }

    /// @explain @purpose 高さの一覧を手放す。確保した領域を次の高さ格子の生成で使い回すために使う。
    pub fn into高さlist(self) -> Vec<メートル> {
        self.高さ一覧
    }

    /// @explain @contract 格子添字で高さメートルを参照する。範囲外は型付きエラーにする。
    pub fn try_高さ(&self, 格子添字x: i32, 格子添字z: i32) -> Result<メートル, 高さ格子エラー> {
        let 添字 = try_calc配列添字(self.諸元, 格子添字x, 格子添字z)?;
        self.高さ一覧.get(添字).copied().ok_or(高さ格子エラー::格子添字範囲外 { x: 格子添字x, z: 格子添字z })
    }
}

fn try_calc配列添字(諸元: 高さ格子諸元, 格子添字x: i32, 格子添字z: i32) -> Result<usize, 高さ格子エラー> {
    let 重なり = i32::from(諸元.重なり幅());
    let 上限 = 諸元.格子添字上限();
    let 範囲外 = 高さ格子エラー::格子添字範囲外 { x: 格子添字x, z: 格子添字z };
    if 格子添字x < -重なり || 格子添字x > 上限 || 格子添字z < -重なり || 格子添字z > 上限 {
        return Err(範囲外);
    }
    let 辺 = i32::try_from(諸元.保存辺長()).map_err(|_| 高さ格子エラー::標本数表現不能(諸元.標本数()))?;
    let 位置 = (格子添字z + 重なり) * 辺 + (格子添字x + 重なり);
    usize::try_from(位置).map_err(|_| 範囲外)
}
