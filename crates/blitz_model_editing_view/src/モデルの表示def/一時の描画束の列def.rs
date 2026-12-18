//! @explain @coupled @see 一時の描画束の列: 展開した形・予告・動かす個体に共通の出し入れ。
//! 形の番号と配置は置き場所が決める。描画束と画像の対応はここだけで保つ。
//! 参照: `_doc/設計/シーン構造の実装の設計.md` の判断10。

use std::collections::{BTreeMap, HashMap};
use std::hash::Hash;

use blitz_editor_core::{描画アセットの版, 開いているファイルの管理};
use blitz_editor_draw_bundle::描画束の借用;
use blitz_model_editing_core::画像の識別子;
use blitz_prefab_editing_core::{ゲームオブジェクトの識別子, プレハブ};
use blitz_render::描画束ID;

use super::薄く描く形の表示def::{薄く描く形の描画状態, 選んでいない形の描き方};
use super::送った画像map::送った画像Map;
use crate::シーンビューで扱う形def::扱う形の材質と画像;
use crate::モデルの配置def::モデルの配置;
use crate::薄く描く形def::薄く描く形;

/// @explain 一時の形とは、描画束へ渡す番号・画像の持ち主・メッシュと変換・描き方の組のことである。
pub(super) struct 一時の形<'借用, 参照先> {
    pub(super) 番号: 描画束ID,
    pub(super) 画像の持ち主: 参照先,
    pub(super) 形: 薄く描く形<'借用>,
    pub(super) 描き方: 選んでいない形の描き方<'借用>,
}

impl<'借用> 一時の形<'借用, 描画アセットの版> {
    pub(super) fn findプレハブの形(管理: &'借用 開いているファイルの管理, 版: 描画アセットの版, 物: ゲームオブジェクトの識別子, 配置: モデルの配置, 番号: 描画束ID) -> Option<Self> {
        let 参照先 = 管理.find描画用のアセット::<プレハブ>(版)?;
        let 映している形 = 参照先.findゲームオブジェクトの映している形(物)?;
        let 全体 = 参照先.モデル全体の値();
        let 材質と画像 = 扱う形の材質と画像::from材質mapと名前付きの画像map(全体.材質map(), 全体.名前付きの画像map());
        Some(Self {
            番号,
            画像の持ち主: 版,
            形: 薄く描く形::from描画アセット(版, 映している形, 配置),
            描き方: 選んでいない形の描き方::材質付き(材質と画像),
        })
    }
}

/// @explain 一時の描画束の列とは、描画束の番号順に前回の描画状態を保つ表のことである。揃えるときに書き換わる。
pub(super) struct 一時の描画束の列<参照先> {
    描いた形map: BTreeMap<u64, 描いた一時の形<参照先>>,
    世代: u64,
}

struct 描いた一時の形<参照先> {
    世代: u64,
    画像の持ち主: 参照先,
    状態: 薄く描く形の描画状態,
}

impl<参照先> Default for 一時の描画束の列<参照先> {
    fn default() -> Self {
        Self { 描いた形map: BTreeMap::new(), 世代: 0 }
    }
}

impl<参照先: Copy + Hash + Eq> 一時の描画束の列<参照先> {
    pub(super) fn 揃える<'借用>(&mut self, 形list: impl Iterator<Item = 一時の形<'借用, 参照先>>, 画像map: &mut HashMap<参照先, 送った画像Map>, 借用: &mut 描画束の借用<'_>) {
        self.世代 = self.世代.wrapping_add(1);
        for 一時の形 { 番号, 画像の持ち主, 形, 描き方 } in 形list {
            let 画像 = 画像map.entry(画像の持ち主).or_default();
            self.描いた形map
                .entry(番号.番号を返す())
                .and_modify(|前| {
                    前.世代 = self.世代;
                    前.画像の持ち主 = 画像の持ち主;
                    前.状態.揃える(&形, 描き方, 画像, 借用);
                })
                .or_insert_with(|| 描いた一時の形 {
                    世代: self.世代,
                    画像の持ち主,
                    状態: 薄く描く形の描画状態::from番号と初めて描く形(番号, &形, 描き方, 画像, 借用),
                });
        }
        for (_, 前) in self.描いた形map.extract_if(.., |_, 前| 前.世代 != self.世代) {
            前.状態.外す(借用);
        }
    }

    pub(super) fn iter状態(&self) -> impl Iterator<Item = &薄く描く形の描画状態> {
        self.描いた形map.values().map(|形| &形.状態)
    }

    pub(super) fn iter参照する画像(&self) -> impl Iterator<Item = (参照先, 画像の識別子)> + '_ {
        self.描いた形map.values().flat_map(|形| 形.状態.iter参照する画像().map(move |画像| (形.画像の持ち主, 画像)))
    }

    pub(super) fn 全部外す(&mut self, 借用: &mut 描画束の借用<'_>) {
        for (_, 形) in std::mem::take(&mut self.描いた形map) {
            形.状態.外す(借用);
        }
    }

    pub(super) fn set出どころを閉じた後の状態(&mut self) {
        self.描いた形map.clear();
    }
}
