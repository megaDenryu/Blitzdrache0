//! 先行順の根を表し、親への参照と元のゲームオブジェクトの番号が木を構成することを確認する。

use std::collections::HashSet;

use blitz_math::{ローカル, 変換};

use super::変換の確認::{checkアフィン変換, checkローカル変換};
use super::{プレハブの生成Error, 元のゲームオブジェクトの番号, 根の添字};
use crate::asset::静的TRS;

/// 親の根からこの根を配置するための二つの変換。根自身のローカル変換を適用してから、親までの変換を適用する。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 動く部分木の根 {
    pub 親の根: Option<根の添字>,
    pub 元のゲームオブジェクト: Option<元のゲームオブジェクトの番号>,
    pub 親の根から親までの変換: 変換<ローカル, ローカル>,
    pub ローカル変換: 静的TRS,
}

impl 動く部分木の根 {
    pub fn プレハブ全体の根() -> Self {
        Self {
            親の根: None,
            元のゲームオブジェクト: None,
            親の根から親までの変換: 変換::恒等(),
            ローカル変換: 静的TRS::default(),
        }
    }
}

pub(super) fn check根の列(根の列: &[動く部分木の根]) -> Result<(), プレハブの生成Error> {
    let Some((先頭, 後続)) = 根の列.split_first() else {
        return Err(プレハブの生成Error::根がない);
    };
    let ローカル変換 = 先頭.ローカル変換;
    let [x, y, z, w] = ローカル変換.回転().境界用xyzw配列();
    let 恒等の位置と大きさ = 静的TRS::default();
    if 先頭.親の根.is_some()
        || 先頭.元のゲームオブジェクト.is_some()
        || 先頭.親の根から親までの変換 != 変換::恒等()
        || ローカル変換.平行移動() != 恒等の位置と大きさ.平行移動()
        || ローカル変換.スケール() != 恒等の位置と大きさ.スケール()
        || [x, y, z, w.abs()] != [0.0, 0.0, 0.0, 1.0]
    {
        return Err(プレハブの生成Error::プレハブ全体の根が不正);
    }
    let mut 元の番号の集合 = HashSet::new();
    for (添字, 根) in (1..).zip(後続) {
        let 現在の根 = 根の添字::new(添字);
        if 根.親の根.is_none_or(|親| 親.添字() >= 添字) {
            return Err(プレハブの生成Error::親の根が先行しない { 根の添字: 現在の根, 親の根: 根.親の根 });
        }
        let Some(元の番号) = 根.元のゲームオブジェクト else {
            return Err(プレハブの生成Error::元のゲームオブジェクトがない(現在の根));
        };
        if !元の番号の集合.insert(元の番号) {
            return Err(プレハブの生成Error::元のゲームオブジェクトが重複(元の番号));
        }
        checkアフィン変換(根.親の根から親までの変換)?;
        checkローカル変換(根.ローカル変換)?;
    }
    Ok(())
}
