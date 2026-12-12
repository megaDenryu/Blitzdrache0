//! 描く面の材質から実行用の材質の表を作る。材質と画像は、元のプレハブのアセットの識別子と組にした鍵で区別し、基本色の画像は鍵ごとに一度だけ格納する(設計書の決め5)。

use std::collections::BTreeMap;
use std::collections::btree_map::Entry;

use blitz_engine::マテリアルデータ;
use blitz_model_editing_core::材質の識別子;
use blitz_model_runtime_mesh::{to割り当てた面の材質, 未割り当ての面の材質};
use blitz_prefab_editing_core::{アセットの識別子, プレハブ};

use crate::プレハブの書き出しError;
use crate::基本色の画像の格納::try_基本色の画像を格納する;

/// 鍵の順に、未割り当てを先頭にして使う材質だけを表へ積む。
pub(crate) fn try_材質の表を組む(
    プレハブmap: &BTreeMap<アセットの識別子, &プレハブ>, 鍵の列: impl Iterator<Item = Option<(アセットの識別子, 材質の識別子)>>
) -> Result<Vec<マテリアルデータ>, プレハブの書き出しError> {
    let mut 格納した画像 = BTreeMap::new();
    let mut 表 = Vec::new();
    for 鍵 in 鍵の列 {
        let Some((アセット, 識別子)) = 鍵 else {
            表.push(未割り当ての面の材質());
            continue;
        };
        let 全体の値 = プレハブmap[&アセット].モデル全体の値();
        let 材質 = 全体の値.材質map().find材質(識別子).ok_or(プレハブの書き出しError::材質が無い(識別子))?;
        let mut データ = to割り当てた面の材質(材質);
        if let (Some(画像の識別子), マテリアルデータ::金属粗さPBR(値)) = (材質.基本色の画像(), &mut データ) {
            let テクスチャ = match 格納した画像.entry((アセット, 画像の識別子)) {
                Entry::Occupied(項目) => 項目.into_mut(),
                Entry::Vacant(項目) => {
                    let 画像 = 全体の値.名前付きの画像map().find画像(画像の識別子).ok_or(プレハブの書き出しError::基本色の画像が無い { 材質: 識別子, 画像: 画像の識別子 })?;
                    項目.insert(try_基本色の画像を格納する(画像.画像()).map_err(|理由| プレハブの書き出しError::基本色の画像を格納できない {
                        画像: 画像の識別子, 理由: Box::new(理由)
                    })?)
                }
            };
            値.ベースカラー = Some(テクスチャ.clone());
        }
        表.push(データ);
    }
    Ok(表)
}
