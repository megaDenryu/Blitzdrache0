//! eguiのテクスチャデルタは部分パッチ(`pos: Some`)を送ることがあるが、blitz_render
//! のUIテクスチャAPIは全体登録のみを提供する(判断33)。ここでCPU側にテクスチャの
//! 全体像を鏡として保持し、部分パッチを反映した「常に全体を表すrgba8」へ変換する。

use std::collections::HashMap;

use super::uiテクスチャの更新の定義::UIテクスチャの更新;
use super::テクスチャ識別子の変換;
use super::画像の部分更新の定義::{画像の書き込み位置, 画像の部分更新};

// 1枚のUIテクスチャの全体像。部分パッチを書き込まれ、登録のたびに全体の素材を作る。
struct 鏡像 {
    幅: usize,
    高さ: usize,
    rgba8: Vec<u8>,
}

impl 鏡像 {
    fn 全体の画像から作る(画像: 画像の部分更新) -> Self {
        let [幅, 高さ] = 画像.寸法();
        Self {
            幅, 高さ, rgba8: 画像.画素を引き取る()
        }
    }

    // 鏡の無い画像へ部分パッチが届いたときは、パッチの寸法の画像として始める。
    fn 部分の画像で始める(パッチ: &画像の部分更新) -> Self {
        let [幅, 高さ] = パッチ.寸法();
        Self {
            幅, 高さ, rgba8: パッチ.rgba8().to_vec()
        }
    }

    fn 部分を書き込む(&mut self, 位置: 画像の書き込み位置, 部分更新: &画像の部分更新) {
        let [パッチ幅, パッチ高さ] = 部分更新.寸法();
        let [x, y] = 位置.位置();
        for 行 in 0..パッチ高さ {
            let 全体開始位置 = ((y + 行) * self.幅 + x) * 4;
            let パッチ開始位置 = 行 * パッチ幅 * 4;
            self.rgba8[全体開始位置..全体開始位置 + パッチ幅 * 4].copy_from_slice(&部分更新.rgba8()[パッチ開始位置..パッチ開始位置 + パッチ幅 * 4]);
        }
    }

    fn uiテクスチャ素材を作る(&self) -> Result<blitz_render::UIテクスチャ素材, blitz_render::UIテクスチャ素材エラー> {
        blitz_render::UIテクスチャ素材::生成する(画像の寸法をテクスチャ素材の寸法へ変換する(self.幅), 画像の寸法をテクスチャ素材の寸法へ変換する(self.高さ), self.rgba8.clone())
    }
}

pub(super) struct テクスチャミラー {
    表: HashMap<egui::TextureId, 鏡像>,
}

impl テクスチャミラー {
    pub(super) fn 生成する() -> Self {
        Self { 表: HashMap::new() }
    }

    // パッチを鏡へ反映し、更新後の全体像を返す。
    fn 反映して全体を得る(&mut self, id: egui::TextureId, delta: &egui::epaint::ImageDelta) -> &鏡像 {
        let パッチ = 画像の部分更新::生成する(delta.image.size(), 画像データをrgba8へ変換する(&delta.image)).unwrap_or_else(|誤り| panic!("eguiの画像の画素数が寸法と合わない(eguiのColorImageの不変条件が破れた): {誤り}"));
        match delta.pos {
            None => {
                self.表.insert(id, 鏡像::全体の画像から作る(パッチ));
                &self.表[&id]
            }
            Some([x, y]) => {
                let 鏡 = self.表.entry(id).or_insert_with(|| 鏡像::部分の画像で始める(&パッチ));
                鏡.部分を書き込む(画像の書き込み位置::生成する([x, y]), &パッチ);
                鏡
            }
        }
    }

    fn 削除する(&mut self, id: egui::TextureId) {
        self.表.remove(&id);
    }

    // 差分の登録(部分更新を含む)を鏡へ反映して全体の登録へ写し、続けて削除を写す。並びはeguiの差分の並びを保つ。
    pub(super) fn 差分を反映して更新の列を作る(&mut self, 差分: &egui::TexturesDelta) -> Result<Vec<UIテクスチャの更新>, blitz_render::UIテクスチャ素材エラー> {
        let mut 更新の列 = Vec::with_capacity(差分.set.len() + 差分.free.len());
        for (id, パッチ) in &差分.set {
            let 素材 = self.反映して全体を得る(*id, パッチ).uiテクスチャ素材を作る()?;
            更新の列.push(UIテクスチャの更新::登録(テクスチャ識別子の変換::eguiのテクスチャidをuiテクスチャidへ変換する(*id), 素材));
        }
        for id in &差分.free {
            self.削除する(*id);
            更新の列.push(UIテクスチャの更新::削除(テクスチャ識別子の変換::eguiのテクスチャidをuiテクスチャidへ変換する(*id)));
        }
        Ok(更新の列)
    }
}

// テクスチャ寸法(egui由来、実運用でu32に収まる)をu32へ変換する。
fn 画像の寸法をテクスチャ素材の寸法へ変換する(値: usize) -> u32 {
    u32::try_from(値).unwrap_or_else(|_| panic!("UIテクスチャ寸法がu32に収まらない: {値}"))
}

fn 画像データをrgba8へ変換する(データ: &egui::ImageData) -> Vec<u8> {
    match データ {
        egui::ImageData::Color(画像) => 画像.pixels.iter().flat_map(|色| 色.to_array()).collect(),
    }
}

#[cfg(test)]
#[path = "テクスチャミラーの定義/鏡像の試験.rs"]
mod 鏡像の試験;
