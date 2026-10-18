//! 接触物性のテストが共有する材質の見本と組み立ての手順。混合の性質を見るテストと、組み立ての拒否を見るテストの両方が同じ
//! 材質の並びを読むため、見本をここへ1つだけ置く。
//! 参照: `_doc/設計/剛体の状態と接触.md`「判断15: 接触物性は両表面の物性から混合則で決め、既定則と材質対の上書き表を持つ」

#![cfg(test)]
#![allow(clippy::unwrap_used)]

use crate::{反発係数, 接触物性, 摩擦係数, 材質の識別子, 混合則, 混合則の組み立て, 表面物性};

// 材質の見本。番号・静止摩擦・動摩擦・反発の順で、木(0.6/0.4/0.2)・氷(0.05/0.02/0.1)・ゴム(1.2/1.0/0.9)を表す。
pub(crate) const 見本一覧: [(u32, f32, f32, f32); 3] = [(0, 0.6, 0.4, 0.2), (1, 0.05, 0.02, 0.1), (2, 1.2, 1.0, 0.9)];

impl 表面物性 {
    pub(crate) fn from係数の値(静止: f32, 動: f32, 反発: f32) -> Self {
        Self::try_new(摩擦係数::try_new(静止).unwrap(), 摩擦係数::try_new(動).unwrap(), 反発係数::try_new(反発).unwrap()).unwrap()
    }
}

impl 接触物性 {
    pub(crate) fn from係数の値(静止: f32, 動: f32, 反発: f32) -> Self {
        Self::try_new(摩擦係数::try_new(静止).unwrap(), 摩擦係数::try_new(動).unwrap(), 反発係数::try_new(反発).unwrap()).unwrap()
    }
}

impl 混合則の組み立て {
    pub(crate) fn from見本一覧() -> Self {
        let mut 組み立て = Self::new();
        for (番号, 静止, 動, 反発) in 見本一覧 {
            組み立て.try_表面物性を登録する(材質の識別子::new(番号), 表面物性::from係数の値(静止, 動, 反発)).unwrap();
        }
        組み立て
    }
}

impl 混合則 {
    pub(crate) fn from見本一覧() -> Self {
        混合則の組み立て::from見本一覧().try_組み立てる().unwrap()
    }
}
