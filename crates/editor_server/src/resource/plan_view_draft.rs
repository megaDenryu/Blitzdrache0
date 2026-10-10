//! 見下ろし図の下書きの型契約。チャンク構造のJSONへ併存して保存する編集資源であり、高さ格子と材質重みの正本を
//! 生成するための入力である(正本ではない)。
//! 参照: `_doc/設計/見下ろし図による地形編集.md`「判断1」「判断4」

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use super::coarse_cell_paint::粗マスの塗り;
use super::contour_line::等高線;
use super::numeric_check::check最小件数以上であること;
use super::validation_error::資源の確認Error;

/// 粗マスの一辺の既定値。2メートル刻みの格子なら16メートルの粗マスになる(参照: 設計正本「判断4」)。
pub const 既定の粗マスの一辺の升目数: u32 = 8;

/// 見下ろし図の下書きとは、1チャンクの等高線一覧と粗マスの塗りをまとめた編集資源のことである。
/// 粗マスの一辺は高さ格子の升目を縦横いくつまとめるかであり、塗りの列と行はこの一辺を単位に数える。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
pub struct 見下ろし図の下書き {
    pub 等高線一覧: Vec<等高線>,
    pub 粗マスの一辺の升目数: u32,
    pub 粗マスの塗り一覧: Vec<粗マスの塗り>,
}

impl 見下ろし図の下書き {
    pub fn 空の下書きを作る(粗マスの一辺の升目数: u32) -> Self {
        Self {
            等高線一覧: Vec::new(),
            粗マスの一辺の升目数,
            粗マスの塗り一覧: Vec::new(),
        }
    }

    pub fn check(&self) -> Result<(), 資源の確認Error> {
        check最小件数以上であること("見下ろし図の下書き.粗マスの一辺の升目数", self.粗マスの一辺の升目数, 1)?;
        for 等高線 in &self.等高線一覧 {
            等高線.check()?;
        }
        let mut 見た位置 = BTreeSet::new();
        for 塗り in &self.粗マスの塗り一覧 {
            塗り.check()?;
            if !見た位置.insert((塗り.列, 塗り.行)) {
                return Err(資源の確認Error::組み合わせが成り立たない {
                    フィールド名: "見下ろし図の下書き.粗マスの塗り一覧",
                    説明: format!("列{}行{}の粗マスの塗りが2つ以上ある", 塗り.列, 塗り.行),
                });
            }
        }
        Ok(())
    }

    /// 区画割りを知る場所(チャンク構造の保存経路)が呼ぶ。下書き自身は区画割りを持たないため`検証する`には含めない。
    pub fn check粗マスの一辺が格子解像度を割り切ること(一辺: u32, 格子解像度: u32) -> Result<(), 資源の確認Error> {
        check最小件数以上であること("見下ろし図の下書き.粗マスの一辺の升目数", 一辺, 1)?;
        if 格子解像度.is_multiple_of(一辺) {
            Ok(())
        } else {
            Err(資源の確認Error::組み合わせが成り立たない {
                フィールド名: "見下ろし図の下書き.粗マスの一辺の升目数",
                説明: format!("一辺{一辺}はチャンクあたり格子解像度{格子解像度}を割り切らない"),
            })
        }
    }
}
