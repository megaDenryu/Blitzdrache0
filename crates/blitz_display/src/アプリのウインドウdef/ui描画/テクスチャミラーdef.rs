//! @purpose @explain @contract @external egui の差分を、UI テクスチャの登録・部分の書き換え・削除へ変換する。鏡像map のキーは共有画像か倍率別グリフアトラスかを区別する値である。
//! 部分の差分と同寸法の全体差分は部分の書き換えにする。登録ではレンダラーが画像を作り直し、転送の完了を待つためである。
//! 登録には拡大と縮小の補間を指定し、部分の書き換えは登録時の補間を使う。使われなくなったグリフアトラスの倍率はキーから調べ、空の差分の実行も使用中とみなす。
//! egui の契約では、解放(`free`)はその実行のメッシュを描いた後に反映する。そのためテクスチャミラーは、解放と使われなくなったグリフアトラスの削除を、次回反映する更新の先頭へ回す。呼び出し側は、1回の反映で得たメッシュを描いてから、次の反映を呼び出す。

use std::collections::HashMap;

use super::UI実行のテクスチャ差分;
use super::uiテクスチャの更新def::UIテクスチャの更新;
use super::uiテクスチャの更新の生成error::UIテクスチャの更新の生成Error;
use super::テクスチャの補間の変換;
use super::削除の待ち行列def::削除の待ち行列;
use super::描画用のテクスチャ識別子def::描画用のテクスチャ識別子;
use super::画像の部分更新def::{画像の書き込み位置, 画像の部分更新};
use super::鏡像def::鏡像;

pub(super) struct テクスチャミラー {
    鏡像map: HashMap<描画用のテクスチャ識別子, 鏡像>,
    次回へ持ち越す削除の待ち行列: 削除の待ち行列, // 鏡像から外した、まだ削除の更新にしていない画像の識別子
}

impl テクスチャミラー {
    pub(super) fn new() -> Self {
        Self {
            鏡像map: HashMap::new(),
            次回へ持ち越す削除の待ち行列: 削除の待ち行列::new(),
        }
    }

    // @explain @contract 全体差分は寸法が同じなら画像を作り直さず、全領域の書き換えにする。
    // このメソッドは、位置が指定された部分更新の差分について、元の画像が鏡像にあり、かつ画像内に収まるときだけ受け入れる。受け入れられない差分は、登録の更新へ作り替えずエラーにする。
    fn try_差分を鏡像へ反映して更新を作る(&mut self, 識別子: 描画用のテクスチャ識別子, 差分: &egui::epaint::ImageDelta) -> Result<UIテクスチャの更新, UIテクスチャの更新の生成Error> {
        let パッチ = 画像の部分更新::try_new(差分.image.size(), to_rgba8の画像データ(&差分.image)).unwrap_or_else(|エラー| panic!("eguiの画像の画素数が寸法と合わない(eguiのColorImageの不変条件が破れた): {エラー}"));
        let 部分の書き換え先 = match (差分.pos.map(画像の書き込み位置::new), self.鏡像map.get_mut(&識別子)) {
            (Some(位置), Some(識別子の鏡像)) => Some((位置, 識別子の鏡像)),
            (None, Some(識別子の鏡像)) if 識別子の鏡像.寸法() == パッチ.寸法() => Some((画像の書き込み位置::new([0, 0]), 識別子の鏡像)),
            (Some(位置), None) => {
                return Err(UIテクスチャの更新の生成Error::元の画像が無い部分更新 {
                    識別子: 識別子.to_uiテクスチャid(), 位置
                });
            }
            (None, _) => None,
        };
        if let Some((位置, 識別子の鏡像)) = 部分の書き換え先 {
            識別子の鏡像
                .try_部分更新を書き込む(位置, &パッチ)
                .map_err(|原因| UIテクスチャの更新の生成Error::from部分更新の書き込みerror(識別子.to_uiテクスチャid(), 原因))?;
            let 素材 = パッチ.寸法().try_画素からuiテクスチャ素材を作る(パッチ.into画素())?;
            return Ok(UIテクスチャの更新::部分の書き換え(識別子.to_uiテクスチャid(), 位置.to_uiテクスチャの書き込み位置(), 素材));
        }
        let 識別子の鏡像 = 鏡像::from全体の画像(パッチ);
        let 素材 = 識別子の鏡像.try_uiテクスチャ素材を作る()?;
        self.鏡像map.insert(識別子, 識別子の鏡像);
        let 補間 = テクスチャの補間の変換::to_uiテクスチャの補間(差分.options);
        Ok(UIテクスチャの更新::登録(識別子.to_uiテクスチャid(), 素材, 補間))
    }

    // @explain @contract 実行順に差分を反映する。同じ倍率のグリフアトラスは同じ鏡像を使い、ほかの画像は倍率によらず共有する。
    // このメソッドは、前回から持ち越した削除を更新の先頭に置き、今回の差分で知らされた解放は次回へ回す。途中で失敗したときは、前回から持ち越した削除と、失敗するまでに鏡像から外した画像の削除を、すべて待ち行列へ残し、次回の反映で再び出す。
    pub(super) fn try_実行ごとのテクスチャ差分を反映する(&mut self, ui実行のテクスチャ差分list: &[UI実行のテクスチャ差分]) -> Result<Vec<UIテクスチャの更新>, UIテクスチャの更新の生成Error> {
        let 持ち越した識別子list = self.次回へ持ち越す削除の待ち行列.take識別子list();
        let mut テクスチャの更新list: Vec<_> = 持ち越した識別子list.iter().map(|識別子| UIテクスチャの更新::削除(識別子.to_uiテクスチャid())).collect();
        match self.try_差分を更新listへ積む(ui実行のテクスチャ差分list, &mut テクスチャの更新list) {
            Ok(()) => Ok(テクスチャの更新list),
            Err(原因) => {
                self.次回へ持ち越す削除の待ち行列.識別子listを先頭へ戻す(持ち越した識別子list);
                Err(原因)
            }
        }
    }

    fn try_差分を更新listへ積む(
        &mut self, ui実行のテクスチャ差分list: &[UI実行のテクスチャ差分], テクスチャの更新list: &mut Vec<UIテクスチャの更新>
    ) -> Result<(), UIテクスチャの更新の生成Error> {
        for 実行 in ui実行のテクスチャ差分list {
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
        self.使われなくなったグリフアトラスの削除を持ち越す(ui実行のテクスチャ差分list);
        Ok(())
    }

    fn 鏡像から外して削除を持ち越す(&mut self, 識別子: 描画用のテクスチャ識別子) {
        self.鏡像map.remove(&識別子);
        self.次回へ持ち越す削除の待ち行列.識別子を預ける(識別子);
    }

    fn 使われなくなったグリフアトラスの削除を持ち越す(&mut self, ui実行のテクスチャ差分list: &[UI実行のテクスチャ差分]) {
        let 使われなくなった識別子list: Vec<_> = self
            .鏡像map
            .keys()
            .copied()
            .filter(|識別子| 識別子.グリフアトラスの倍率().is_some_and(|倍率| !ui実行のテクスチャ差分list.iter().any(|実行| 実行.倍率() == 倍率)))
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
