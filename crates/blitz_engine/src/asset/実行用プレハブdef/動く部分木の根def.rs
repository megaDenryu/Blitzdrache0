//! @explain @contract 先行順の根を表し、親への参照と元のゲームオブジェクトへの経路が木を構成することを確認する。

use std::collections::HashSet;

use blitz_math::{ローカル, 変換};

use super::変換の確認::{checkアフィン変換, checkローカル変換};
use super::{プレハブの生成Error, 元のゲームオブジェクトへの経路, 根の添字};
use crate::asset::静的TRS;

/// @explain 親の根からこの根を配置するための2つの変換。根自身のローカル変換を適用してから、親までの変換を適用する。
/// 根は、元のゲームオブジェクトへの経路で名指す。
#[derive(Debug, Clone, PartialEq)]
pub struct 動く部分木の根 {
    /// @contract @explain 先頭の根は None、後続の根は親の添字と元のゲームオブジェクトへの経路を1組で持つ。経路は根の列の中で重ならない。
    pub 親の根と元のゲームオブジェクト: Option<(根の添字, 元のゲームオブジェクトへの経路)>,
    pub 親の根から親までの変換: 変換<ローカル, ローカル>,
    pub ローカル変換: 静的TRS,
}

impl 動く部分木の根 {
    pub fn プレハブ全体の根() -> Self {
        Self {
            親の根と元のゲームオブジェクト: None,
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
    if 先頭.親の根と元のゲームオブジェクト.is_some()
        || 先頭.親の根から親までの変換 != 変換::恒等()
        || ローカル変換.平行移動() != 恒等の位置と大きさ.平行移動()
        || ローカル変換.スケール() != 恒等の位置と大きさ.スケール()
        || [x, y, z, w.abs()] != [0.0, 0.0, 0.0, 1.0]
    {
        return Err(プレハブの生成Error::プレハブ全体の根が不正);
    }
    let mut 元の経路set = HashSet::new();
    for (添字, 根) in (1..).zip(後続) {
        let 現在の根 = 根の添字::new(添字);
        let Some((親の根, 元の経路)) = &根.親の根と元のゲームオブジェクト else {
            return Err(プレハブの生成Error::親の根が先行しない { 根の添字: 現在の根, 親の根: None });
        };
        if 親の根.添字() >= 添字 {
            return Err(プレハブの生成Error::親の根が先行しない {
                根の添字: 現在の根, 親の根: Some(*親の根)
            });
        }
        if !元の経路set.insert(元の経路) {
            return Err(プレハブの生成Error::元のゲームオブジェクトへの経路が重複(元の経路.clone()));
        }
        checkアフィン変換(根.親の根から親までの変換)?;
        checkローカル変換(根.ローカル変換)?;
    }
    Ok(())
}
