// 親の付け替えの確認: 親を付け替えるコマンドの確認。兄弟の順を変えるコマンドは、ローカル変換を保つ今の親への付け替えとしてここを通る。受け取るのはコマンドの値、返すのは木の書き換えか断る理由である。
// 自分か子孫の下への付け替え(閉路)を断り、動かした後の部分木の一番深いノードが深さの上限を超えないことを確かめる。中身と子の列は動かさず、識別子だけを書き換える。
// 新しいローカル変換Mapのノードは、付け替えで親の空間が変わるTransform付きゲームオブジェクトでなければ断る。そのノードのローカル変換だけを置き換える。

use std::collections::BTreeSet;

use super::{check深さ, try_calc子listに識別子を入れた, 木の編集先};
use crate::木のコマンド::{木の書き換え, 木の書き換えの組み立て};
use crate::木の形::木のノード;
use crate::{ゲームオブジェクト, ゲームオブジェクトの識別子, 兄弟の中の添字, 新しいローカル変換Map, 木のコマンドの確認Error};

impl 木の編集先<'_> {
    pub(super) fn check親を付け替える(
        &self,
        識別子: ゲームオブジェクトの識別子,
        新しい親: ゲームオブジェクトの識別子,
        位置: 兄弟の中の添字,
        新しいローカル変換map: &新しいローカル変換Map,
    ) -> Result<木の書き換え, 木のコマンドの確認Error> {
        let (ノード, 前の親) = self.try_find根でないノードと親(識別子)?;
        let 新しい親のノード = self.try_findノード(新しい親)?;
        if self.木.calc部分木の識別子list(識別子).contains(&新しい親) {
            return Err(木のコマンドの確認Error::閉路を作る付け替え {
                ゲームオブジェクト: 識別子, 新しい親
            });
        }
        check深さ(self.木.calc深さ(新しい親).unwrap_or_default() + 1 + self.木.calc部分木の高さ(識別子))?;
        let 取り除く = |子list: &[ゲームオブジェクトの識別子]| -> Vec<ゲームオブジェクトの識別子> { 子list.iter().copied().filter(|子| *子 != 識別子).collect() };
        let mut 組み立て = 木の書き換えの組み立て::default();
        if 前の親 != 新しい親 {
            let 前の親のノード = self.try_findノード(前の親)?;
            組み立て.setノード(前の親, 前の親のノード.with子list(取り除く(前の親のノード.子list())));
        }
        let 新しい子list = try_calc子listに識別子を入れた(&取り除く(新しい親のノード.子list()), 位置, 識別子)?;
        組み立て.setノード(新しい親, 新しい親のノード.with子list(新しい子list));
        組み立て.setノード(識別子, ノード.with親(新しい親));
        let 空間が変わるset: BTreeSet<ゲームオブジェクトの識別子> = self.木.calc付け替えで親の空間が変わるlist(識別子).into_iter().collect();
        for (置き換える, ローカル変換) in 新しいローカル変換map.iter() {
            if !空間が変わるset.contains(&置き換える) {
                return Err(木のコマンドの確認Error::付け替えで親の空間が変わらない { 動かす: 識別子, 置き換える });
            }
            let (置き換えるノード, transform付き) = self.try_find_transform付きのノード(置き換える)?;
            let 親 = if 置き換える == 識別子 { Some(新しい親) } else { 置き換えるノード.親() };
            let 置き換えた中身 = ゲームオブジェクト::Transform付き(transform付き.withローカル変換(ローカル変換));
            組み立て.setノード(置き換える, 木のノード::from親と子listとゲームオブジェクト(親, 置き換えるノード.子list().to_vec(), 置き換えた中身));
        }
        Ok(self.into書き換え(組み立て))
    }
}
