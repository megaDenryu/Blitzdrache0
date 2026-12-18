//! @purpose @see 建物の格子の保存物の最新の形。トップレベルを「格子」と「装飾」の2区画に分け、格子の区画だけが
//! 組み立ての検査に掛かる。
//!
//! 装飾の区画を中身が無いうちから切っておくのは、検査に乗らない自由配置を後から足すときに、トップレベルの
//! 欄の構成を組み替えずに済ませるためである。区画を後から足すと、既存の保存物が全部旧版になる。
//! 参照: `_doc/計画/エディターからゲームまでの統合の作戦.md`「決定3」

use blitz_assembly::ベイ格子の組み手;
use serde::{Deserialize, Serialize};

use super::error::建物の格子のソースエラー;
use super::升目ソースdef::{升目の座標ソース, 升目ソース};
use super::格子由来の建物定義def::格子由来の建物定義;
use crate::実行時形式へのコンパイル::{建物の入口方向, 建物の入口方向の生成Error, 建物定義ID};

pub const 建物の格子ソースの現在の形式版: u32 = 1;

/// @explain 検査に乗らない自由配置の飾りを収める先。初版は欄を1つも持たない。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct 建物の装飾ソース {}

/// @explain @contract 保存物の入口方向。JSON の形は成分 x と z の2欄であり、読み込みは `建物の入口方向` と同じ非有限の検査を通る。
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
#[serde(transparent)]
pub struct 建物の入口方向ソース {
    方向: 建物の入口方向,
}

impl 建物の入口方向ソース {
    pub fn try_with_x(self, x: f32) -> Result<Self, 建物の入口方向の生成Error> {
        Ok(Self { 方向: self.方向.try_with_x(x)? })
    }

    pub fn try_with_z(self, z: f32) -> Result<Self, 建物の入口方向の生成Error> {
        Ok(Self { 方向: self.方向.try_with_z(z)? })
    }

    pub fn x(&self) -> f32 {
        self.方向.x()
    }

    pub fn z(&self) -> f32 {
        self.方向.z()
    }

    fn to建物の入口方向(self) -> 建物の入口方向 {
        self.方向
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct 升目の複体ソース {
    pub 根の升目: 升目の座標ソース,
    pub 升目一覧: Vec<升目ソース>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[allow(non_snake_case)]
pub struct 建物の格子ソース {
    pub 形式版: u32,
    pub 建物定義ID: 建物定義ID,
    pub 表示名: String,
    pub 入口のローカル方向: 建物の入口方向ソース,
    pub 格子: 升目の複体ソース,
    pub 装飾: 建物の装飾ソース,
}

impl 建物の格子ソース {
    /// @explain @contract 升目を昇順に置き、名指した根で閉じる。升目の宣言の破れと到達の破れはベイ格子の組み手が拒む。
    pub fn try_格子由来の建物定義へ解く(&self) -> Result<格子由来の建物定義, 建物の格子のソースエラー> {
        let 建物定義 = self.建物定義ID.文字列();
        let mut 組み手 = ベイ格子の組み手::empty();
        for 升目 in &self.格子.升目一覧 {
            let 宣言 = 升目.try_領域の宣言へ解く(建物定義)?;
            組み手.try_升目を1つ置く(升目.座標.領域の座標へ解く(), 宣言).map_err(|原因| self.calc升目が成り立たないerror(原因))?;
        }
        let 格子 = 組み手.try_根を定めて閉じる(self.格子.根の升目.領域の座標へ解く()).map_err(|原因| self.calc升目が成り立たないerror(原因))?;
        Ok(格子由来の建物定義::from解けた材料(self.建物定義ID.clone(), self.表示名.clone(), self.入口のローカル方向.to建物の入口方向(), 格子))
    }

    fn calc升目が成り立たないerror(&self, 原因: blitz_assembly::ベイ格子の生成Error) -> 建物の格子のソースエラー {
        建物の格子のソースエラー::升目が成り立たない {
            建物定義: self.建物定義ID.文字列().to_string(),
            原因,
        }
    }
}
