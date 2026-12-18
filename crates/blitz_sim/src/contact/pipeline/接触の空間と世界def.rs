//! @explain @see 接触の空間と世界(判断11・23)。
//! 空間索引(粗い選別)と静的世界の相手・剛体の形状と材質を保持する。
//! 参照: `_doc/設計/剛体の状態と接触.md`「判断11」「判断23」。

use std::collections::BTreeMap;

use blitz_collision::shape::{任意姿勢の直方体, 大域の軸平行の直方体, 直方体の軸ごとの半分の長さ};
use blitz_collision::動く形の空間索引::{動く形の空間索引, 重なりうる形の対};

use super::接触の工程error::接触の工程Error;
use super::細分の予測::try_calc始点と終点の配置から大域の箱;
use crate::contact::形の最小の厚みdef::形の最小の厚み;
use crate::contact::材質の識別子def::材質の識別子;
use crate::contact::静的世界の接触相手def::静的世界の接触相手;
use crate::剛体の状態と作用::{剛体の識別子, 配置};

pub struct 接触の空間と世界 {
    空間索引: 動く形の空間索引,
    静的世界の相手一覧: Vec<(静的世界の接触相手, 任意姿勢の直方体)>,
    剛体の形状一覧: BTreeMap<剛体の識別子, 直方体の軸ごとの半分の長さ>,
    剛体の材質一覧: BTreeMap<剛体の識別子, 材質の識別子>,
}

impl 接触の空間と世界 {
    pub fn new(空間索引: 動く形の空間索引) -> Self {
        Self {
            空間索引,
            静的世界の相手一覧: Vec::new(),
            剛体の形状一覧: BTreeMap::new(),
            剛体の材質一覧: BTreeMap::new(),
        }
    }

    pub fn try_剛体を登録する(&mut self, 識別子: 剛体の識別子, 初期配置: &配置, 半分の長さ: 直方体の軸ごとの半分の長さ, 材質: 材質の識別子) -> Result<(), 接触の工程Error> {
        let 大域の軸平行の直方体 = try_calc始点と終点の配置から大域の箱(初期配置, 初期配置, 半分の長さ)?;
        let 索引id = 識別子.to空間索引の識別子();
        self.空間索引.try_形を1つ登録する(索引id, &大域の軸平行の直方体)?;
        self.剛体の形状一覧.insert(識別子, 半分の長さ);
        self.剛体の材質一覧.insert(識別子, 材質);
        Ok(())
    }

    pub fn 静的世界の接触相手を登録する(&mut self, 相手: 静的世界の接触相手, 直方体: 任意姿勢の直方体) {
        self.静的世界の相手一覧.push((相手, 直方体));
    }

    pub fn try_形状を参照する(&self, 識別子: 剛体の識別子) -> Result<直方体の軸ごとの半分の長さ, 接触の工程Error> {
        self.剛体の形状一覧.get(&識別子).copied().ok_or(接触の工程Error::形状が登録されていない { 識別子 })
    }

    pub fn try_材質を参照する(&self, 識別子: 剛体の識別子) -> Result<材質の識別子, 接触の工程Error> {
        self.剛体の材質一覧.get(&識別子).copied().ok_or(接触の工程Error::材質が登録されていない { 識別子 })
    }

    /// @explain @contract 登録した形が最も薄い向きに持つ厚み(判断12)。3軸の半分の長さの最小を2倍した値であり、深い重なりを解く1細分の補正の上限になる。
    pub fn try_calc形の最小の厚み(&self, 識別子: 剛体の識別子) -> Result<形の最小の厚み, 接触の工程Error> {
        let 半分 = self.try_形状を参照する(識別子)?;
        let mut 最も薄い向きの半分の長さ = 半分.x();
        for 成分 in [半分.y(), 半分.z()] {
            if 成分 < 最も薄い向きの半分の長さ {
                最も薄い向きの半分の長さ = 成分;
            }
        }
        Ok(形の最小の厚み::try_new(最も薄い向きの半分の長さ * 2.0)?)
    }

    pub fn 静的世界の相手一覧(&self) -> &[(静的世界の接触相手, 任意姿勢の直方体)] {
        &self.静的世界の相手一覧
    }

    pub fn try_set形の箱(&mut self, 識別子: 剛体の識別子, 大域箱: &大域の軸平行の直方体) -> Result<(), 接触の工程Error> {
        self.空間索引.try_set形の箱(識別子.to空間索引の識別子(), 大域箱)?;
        Ok(())
    }

    pub fn try_重なりうる形の対を集める(&mut self, 対一覧: &mut Vec<重なりうる形の対>) -> Result<(), 接触の工程Error> {
        self.空間索引.try_重なりうる形の対を集める(対一覧)?;
        Ok(())
    }
}
