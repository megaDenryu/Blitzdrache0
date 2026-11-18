//! egui の差分を、UI テクスチャの登録・部分の書き換え・削除へ変換する。鏡像map のキーは共有画像か倍率別グリフアトラスかを区別する値である。
//! 部分の差分と同寸法の全体差分は部分の書き換えにする。登録ではレンダラーが画像を作り直し、転送の完了を待つためである。
//! 登録は拡大と縮小の補間を運び、部分の書き換えは登録時の補間を使う。使われなくなったグリフアトラスの倍率はキーから調べ、空の差分の実行も使用中に数える。
//! egui の契約では、解放(`free`)はその実行のメッシュを描いた後に当てる。解放と使われなくなったグリフアトラスの削除は、次に反映する実行の更新の先頭へ回す。呼び出し側は、1回の反映の成果のメッシュを描いてから、次の反映を頼む。

use std::collections::HashMap;

use super::uiテクスチャの更新def::UIテクスチャの更新;
use super::テクスチャの補間の変換;
use super::実行のテクスチャの差分;
use super::描画用のテクスチャ識別子def::描画用のテクスチャ識別子;
use super::画像の部分更新def::{画像の書き込み位置, 画像の部分更新};
use super::鏡像def::鏡像;

pub(super) struct テクスチャミラー {
    鏡像map: HashMap<描画用のテクスチャ識別子, 鏡像>,
    描いた後に当てる削除list: Vec<描画用のテクスチャ識別子>, // 鏡像からは外した、まだ削除の更新にしていない識別子
}

impl テクスチャミラー {
    pub(super) fn new() -> Self {
        Self {
            鏡像map: HashMap::new(),
            描いた後に当てる削除list: Vec::new(),
        }
    }

    // 全体差分は寸法が同じなら画像を作り直さず、全領域の書き換えにする。
    fn try_差分を鏡像へ反映して更新を作る(&mut self, 識別子: 描画用のテクスチャ識別子, 差分: &egui::epaint::ImageDelta) -> Result<UIテクスチャの更新, blitz_render::UIテクスチャ素材の生成Error> {
        let パッチ = 画像の部分更新::try_new(差分.image.size(), to_rgba8の画像データ(&差分.image)).unwrap_or_else(|誤り| panic!("eguiの画像の画素数が寸法と合わない(eguiのColorImageの不変条件が破れた): {誤り}"));
        let 書き込み位置 = match (差分.pos, self.鏡像map.get(&識別子)) {
            (Some(位置), Some(_)) => Some(位置),
            (None, Some(識別子の鏡像)) if 識別子の鏡像.寸法() == パッチ.寸法() => Some([0, 0]),
            _ => None,
        };
        let Some(位置) = 書き込み位置 else {
            let 識別子の鏡像 = 鏡像::from全体の画像(パッチ);
            let 素材 = 識別子の鏡像.try_uiテクスチャ素材を作る()?;
            self.鏡像map.insert(識別子, 識別子の鏡像);
            let 補間 = テクスチャの補間の変換::to_uiテクスチャの補間(差分.options);
            return Ok(UIテクスチャの更新::登録(識別子.to_uiテクスチャid(), 素材, 補間));
        };
        let 位置 = 画像の書き込み位置::new(位置);
        if let Some(識別子の鏡像) = self.鏡像map.get_mut(&識別子) {
            識別子の鏡像.部分を書き込む(位置, &パッチ);
        }
        let 素材 = パッチ.寸法().try_画素からuiテクスチャ素材を作る(パッチ.into画素())?;
        Ok(UIテクスチャの更新::部分の書き換え(識別子.to_uiテクスチャid(), 位置.to_uiテクスチャの書き込み位置(), 素材))
    }

    // 実行順に差分を反映する。同じ倍率のグリフアトラスは同じ鏡像を使い、ほかの画像は倍率によらず共有する。
    // 前の反映が残した削除を先頭に置き、この反映の解放は次の反映へ回す。途中で失敗したときは、前の削除を残して次の反映が出し直す。
    pub(super) fn try_実行の差分を反映する(&mut self, 実行のテクスチャの差分list: &[実行のテクスチャの差分]) -> Result<Vec<UIテクスチャの更新>, blitz_render::UIテクスチャ素材の生成Error> {
        let 前から残る件数 = self.描いた後に当てる削除list.len();
        let mut テクスチャの更新list: Vec<_> = self.描いた後に当てる削除list.iter().map(|識別子| UIテクスチャの更新::削除(識別子.to_uiテクスチャid())).collect();
        for 実行 in 実行のテクスチャの差分list {
            let 倍率 = 実行.倍率();
            for (id, 差分) in &実行.差分().set {
                let 識別子 = 描画用のテクスチャ識別子::from_eguiの識別子と倍率(*id, 倍率);
                テクスチャの更新list.push(self.try_差分を鏡像へ反映して更新を作る(識別子, 差分)?);
            }
            for id in &実行.差分().free {
                let 識別子 = 描画用のテクスチャ識別子::from_eguiの識別子と倍率(*id, 倍率);
                self.鏡像から外して削除を持ち越す(識別子);
            }
        }
        self.使われなくなったグリフアトラスの削除を持ち越す(実行のテクスチャの差分list);
        self.描いた後に当てる削除list = self.描いた後に当てる削除list.split_off(前から残る件数);
        Ok(テクスチャの更新list)
    }

    fn 鏡像から外して削除を持ち越す(&mut self, 識別子: 描画用のテクスチャ識別子) {
        self.鏡像map.remove(&識別子);
        self.描いた後に当てる削除list.push(識別子);
    }

    fn 使われなくなったグリフアトラスの削除を持ち越す(&mut self, 実行のテクスチャの差分list: &[実行のテクスチャの差分]) {
        let 使われなくなった識別子list: Vec<_> = self
            .鏡像map
            .keys()
            .copied()
            .filter(|識別子| 識別子.グリフアトラスの倍率().is_some_and(|倍率| !実行のテクスチャの差分list.iter().any(|実行| 実行.倍率() == 倍率)))
            .collect();
        for 識別子 in 使われなくなった識別子list {
            self.鏡像から外して削除を持ち越す(識別子);
        }
    }
}

fn to_rgba8の画像データ(データ: &egui::ImageData) -> Vec<u8> {
    match データ {
        egui::ImageData::Color(画像) => 画像.pixels.iter().flat_map(|色| 色.to_array()).collect(),
    }
}
