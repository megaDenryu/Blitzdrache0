// @explain @purpose @contract @coupled @see 複製の確認: 部分木を複製するコマンドの確認。部分木を同じ親の下の次の位置へコピーする。受け取るのはコマンドの値、返すのは木の書き換えか断る理由である。
// コピーのゲームオブジェクトには、始まりから先行順に連番の識別子を当てる。部分木の中のゲームオブジェクトが指す形は、先行順で最初に現れた順に、始まりから連番の新しい形の識別子を当ててコピーする。部分木の中で同じ形を指していたゲームオブジェクトは、コピーでも同じ新しい形を指す。
// ゲームの物の型の参照のうち、部分木の中の先を指すものは、コピーの中の新しい先へ付け替える。外の先を指す参照はそのまま持つ。付け替えないと、部屋を複製したとき新しい扉が元のスイッチを指し、そのままでは参照先が存在してしまい、誤った結びに気づけなくなるためである(契約B2)。
// 形のコピーは、形の `Arc` を共有して入れる。コピーのどちらかを書き換えると、書き換える側が `Arc` から形を複製する(形の `Clone`)ので、積み重ねから作り直さない。読んだ直後に控えの識別子が揃っている状態も `Clone` で保たれる。

use std::collections::BTreeMap;

use blitz_model_editing_core::形の識別子;

use super::木の編集先;
use crate::木のコマンド::{木の書き換え, 木の書き換えの組み立て};
use crate::木の形::木のノード;
use crate::{ゲームオブジェクト, ゲームオブジェクトの識別子, 木のコマンドの確認Error};

impl 木の編集先<'_> {
    pub(super) fn check部分木を複製する(
        &self, 部分木の根: ゲームオブジェクトの識別子, 識別子の始まり: ゲームオブジェクトの識別子, 形の識別子の始まり: 形の識別子
    ) -> Result<木の書き換え, 木のコマンドの確認Error> {
        let (_, 親) = self.try_find根でないノードと親(部分木の根)?;
        let 親のノード = self.try_findノード(親)?;
        let 元の識別子list = self.木.calc部分木の識別子list(部分木の根);
        self.checkノードの数(元の識別子list.len())?;
        let 識別子の対応: BTreeMap<_, _> = 元の識別子list.iter().copied().zip(self.check発行できるゲームオブジェクトの識別子list(識別子の始まり, 元の識別子list.len())?).collect();
        let 元の形list = self.calc部分木の中の形list(&元の識別子list);
        let 形の対応: BTreeMap<_, _> = 元の形list.iter().copied().zip(self.check発行できる形の識別子list(形の識別子の始まり, 元の形list.len())?).collect();
        let 対応する識別子 = |元: ゲームオブジェクトの識別子| 識別子の対応.get(&元).copied().unwrap_or(元);
        let 対応する形 = |元: 形の識別子| 形の対応.get(&元).copied().unwrap_or(元);
        let mut 組み立て = 木の書き換えの組み立て::default();
        for 元 in &元の識別子list {
            let 元のノード = self.try_findノード(*元)?;
            let コピーの親 = if *元 == 部分木の根 { 親 } else { 元のノード.親().map_or(親, 対応する識別子) };
            let 中身 = match 元のノード.ゲームオブジェクト().find_transform付き() {
                None => 元のノード.ゲームオブジェクト().clone(),
                Some(transform付き) => ゲームオブジェクト::Transform付き(
                    transform付き
                        .withコンポーネントlist(transform付き.コンポーネントlist().with指す形を置き換えた(対応する形))
                        .withゲームの物の型と参照(transform付き.ゲームの物の型と参照().with参照の先を置き換えた(対応する識別子)),
                ),
            };
            let コピー = 木のノード::from親と子listとゲームオブジェクト(Some(コピーの親), 元のノード.子list().iter().copied().map(対応する識別子).collect(), 中身);
            組み立て.setノード(対応する識別子(*元), コピー);
        }
        for (元の形, 新しい形) in &形の対応 {
            let 元の項目 = self.try_find形(*元の形)?;
            組み立て.set新しい形(*新しい形, 元の項目.名前().clone(), 元の項目.共有する形().clone());
        }
        let 根の位置 = 親のノード.子list().iter().position(|子| *子 == 部分木の根).map_or(0, |位置| 位置 + 1);
        let mut 親の子list = 親のノード.子list().to_vec();
        親の子list.insert(根の位置, 対応する識別子(部分木の根));
        組み立て.setノード(親, 親のノード.with子list(親の子list));
        Ok(self.into書き換え(組み立て))
    }

    // @explain 先行順に並べたゲームオブジェクトが指す形を、最初に現れた順に重複なく並べた列。
    fn calc部分木の中の形list(&self, 識別子list: &[ゲームオブジェクトの識別子]) -> Vec<形の識別子> {
        let mut 形list: Vec<形の識別子> = Vec::new();
        for 形 in 識別子list.iter().filter_map(|識別子| self.木.findゲームオブジェクト(*識別子)).flat_map(ゲームオブジェクト::iter指す形) {
            if !形list.contains(&形) {
                形list.push(形);
            }
        }
        形list
    }
}
