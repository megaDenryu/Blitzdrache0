// 消すの確認: 部分木を消すコマンドと、コンポーネントを外すコマンドの確認。どちらも、形を指すゲームオブジェクトが無くなる操作であり、同じコマンドの中で、どのゲームオブジェクトからも指されなくなった形を形Mapから消す(判断4の5)。受け取るのはコマンドの値、返すのは木の書き換えか断る理由である。

use std::collections::BTreeSet;

use blitz_model_editing_core::形の識別子;

use super::木の編集先;
use crate::木のコマンド::木の書き換えの組み立て;
use crate::{コンポーネントKind, ゲームオブジェクト, ゲームオブジェクトの識別子, 木のコマンドの確認Error, 木の書き換え};

impl 木の編集先<'_> {
    pub(super) fn check部分木を消す(&self, 部分木の根: ゲームオブジェクトの識別子) -> Result<木の書き換え, 木のコマンドの確認Error> {
        let (_, 親) = self.find根でないノードと親(部分木の根)?;
        let 親のノード = self.findノード(親)?;
        let 消すset: BTreeSet<ゲームオブジェクトの識別子> = self.木.calc部分木の識別子list(部分木の根).into_iter().collect();
        let mut 組み立て = 木の書き換えの組み立て::default();
        組み立て.setノード(親, 親のノード.with子list(親のノード.子list().iter().copied().filter(|子| *子 != 部分木の根).collect()));
        for 識別子 in &消すset {
            組み立て.setノードを消す(*識別子);
        }
        for 形 in self.calc指されなくなる形list(&消すset) {
            組み立て.set形を消す(形);
        }
        Ok(組み立て.into書き換え())
    }

    pub(super) fn checkコンポーネントを外す(&self, 識別子: ゲームオブジェクトの識別子, 種類: コンポーネントKind) -> Result<木の書き換え, 木のコマンドの確認Error> {
        let ノード = self.findノード(識別子)?;
        let ゲームオブジェクト::Transform付き(transform付き) = ノード.ゲームオブジェクト() else {
            return Err(木のコマンドの確認Error::整理用ゲームオブジェクトに当てた { ゲームオブジェクト: 識別子 });
        };
        let コンポーネントが無い = 木のコマンドの確認Error::コンポーネントが無い { ゲームオブジェクト: 識別子, 種類 };
        let 外す = transform付き.コンポーネントlist().find(種類).ok_or(コンポーネントが無い)?;
        let 外した後 = transform付き.コンポーネントlist().find外した後(種類).ok_or(コンポーネントが無い)?;
        let mut 組み立て = 木の書き換えの組み立て::default();
        組み立て.setノード(識別子, ノード.withゲームオブジェクト(ゲームオブジェクト::Transform付き(transform付き.withコンポーネントlist(外した後))));
        if 外す.指す形().is_some() {
            for 形 in self.calc指されなくなる形list(&BTreeSet::from([識別子])) {
                組み立て.set形を消す(形);
            }
        }
        Ok(組み立て.into書き換え())
    }

    // 名指したゲームオブジェクトの集まりが形を指すのをやめたときに、どのゲームオブジェクトからも指されなくなる形。集まりの中から指され、集まりの外からは指されない形である。
    fn calc指されなくなる形list(&self, やめるset: &BTreeSet<ゲームオブジェクトの識別子>) -> Vec<形の識別子> {
        let mut 中から指す形 = BTreeSet::new();
        let mut 外から指す形 = BTreeSet::new();
        for (識別子, ノード) in self.木.iterノード() {
            if let Some(形) = ノード.ゲームオブジェクト().find指す形() {
                if やめるset.contains(&識別子) { 中から指す形.insert(形) } else { 外から指す形.insert(形) };
            }
        }
        中から指す形.difference(&外から指す形).copied().collect()
    }
}
