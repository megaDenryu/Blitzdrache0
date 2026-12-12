// 持ち込みの木の確認: 部分木を持ち込むコマンドが足すゲームオブジェクトの確認と、木の書き換えの組み立て。返すのは木の書き換えか断る理由である。
// 足す先の親があり、位置が子の数以下であり、ノードの数と深さが上限を超えず、識別子が使われておらず、ノードの親が並び順の決まり(最初は足す先の親、ほかは前にあるノード)に合うことを確認する。
// 識別子は、小さい順に見て、前の識別子まで当てた後の次に発行する識別子以下で、使われていないものだけを認める。次に発行する識別子から連番の列も、使われていない古い番号を混ぜた列も通る。
// 新しい形のうち、ノードが指すものを組み立てへ渡す。形Mapへ入れる出し入れは、組み立てを閉じるときに求める。新しい形の確認は `持ち込みの形の確認` が済ませている。

use std::collections::BTreeMap;

use super::super::{check深さ, try_calc子listに識別子を入れた};
use super::持ち込む部分木と木の編集先;
use crate::木のコマンド::{木の書き換え, 木の書き換えの組み立て};
use crate::木の形::木のノード;
use crate::{ゲームオブジェクトの識別子, プレハブのコマンドの確認Error, 持ち込むノードの親, 木のコマンドの確認Error, 部分木の持ち込みの確認Error};

impl 持ち込む部分木と木の編集先<'_> {
    pub(super) fn check部分木を足す(&self) -> Result<木の書き換え, プレハブのコマンドの確認Error> {
        let 先 = self.持ち込み.持ち込む先();
        let 親のノード = self.編集先.try_find子を持てる親(先.親())?;
        let 根 = self.持ち込み.ノードlist().first().ok_or(部分木の持ち込みの確認Error::持ち込むノードが無い)?;
        self.編集先.checkノードの数(self.持ち込み.ノードlist().len())?;
        self.check持ち込む識別子を発行できる()?;
        let 子listmap = self.check親の並び順と深さ()?;
        let 親の子list = try_calc子listに識別子を入れた(親のノード.子list(), 先.位置(), 根.識別子())?;
        let mut 組み立て = 木の書き換えの組み立て::default();
        組み立て.setノード(先.親(), 親のノード.with子list(親の子list));
        for ノード in self.持ち込み.ノードlist() {
            let 親 = match ノード.親() {
                持ち込むノードの親::足す先の親 => 先.親(),
                持ち込むノードの親::列の中(親) => 親,
            };
            let 子list = 子listmap.get(&ノード.識別子()).cloned().unwrap_or_default();
            組み立て.setノード(ノード.識別子(), 木のノード::from親と子listとゲームオブジェクト(Some(親), 子list, ノード.中身().toゲームオブジェクト()));
        }
        for 新しい形 in self.持ち込み.新しい形list() {
            組み立て.set新しい形(新しい形.識別子(), 新しい形.名前().clone(), 新しい形.形().clone());
        }
        Ok(self.編集先.into書き換え(組み立て))
    }

    // 識別子を小さい順に見て、次に発行する識別子以下であり、木で使われていないことを確認する。列の中での重なりは `check親の並び順と深さ` が断る。
    fn check持ち込む識別子を発行できる(&self) -> Result<(), 木のコマンドの確認Error> {
        let 木 = self.編集先.木;
        let 次に発行する識別子 = 木.次に発行する識別子();
        let mut 小さい順の識別子list: Vec<ゲームオブジェクトの識別子> = self.持ち込み.ノードlist().iter().map(|ノード| ノード.識別子()).collect();
        小さい順の識別子list.sort();
        let mut 次 = 次に発行する識別子;
        for 識別子 in 小さい順の識別子list {
            if 識別子 > 次 || 木.findノード(識別子).is_some() {
                return Err(木のコマンドの確認Error::ゲームオブジェクトの識別子を発行できない { 識別子, 次に発行する識別子 });
            }
            次 = 次.max(識別子.calc番号を進めた識別子(1).ok_or(木のコマンドの確認Error::識別子を使い切った)?);
        }
        Ok(())
    }

    // 親が並び順の決まりに合い、識別子が列の中で重ならず、一番深いノードの深さが上限以下であることを確認し、親ごとの子の列(列の順)を返す。
    fn check親の並び順と深さ(&self) -> Result<BTreeMap<ゲームオブジェクトの識別子, Vec<ゲームオブジェクトの識別子>>, プレハブのコマンドの確認Error> {
        let 足す先の親の深さ = self.編集先.木.calc深さ(self.持ち込み.持ち込む先().親()).unwrap_or_default();
        let mut 深さmap: BTreeMap<ゲームオブジェクトの識別子, usize> = BTreeMap::new();
        let mut 子listmap: BTreeMap<ゲームオブジェクトの識別子, Vec<ゲームオブジェクトの識別子>> = BTreeMap::new();
        for (添字, ノード) in self.持ち込み.ノードlist().iter().enumerate() {
            let 合わない = 部分木の持ち込みの確認Error::親が並び順の決まりに合わない {
                ゲームオブジェクト: ノード.識別子()
            };
            let 深さ = match ノード.親() {
                持ち込むノードの親::足す先の親 if 添字 == 0 => 足す先の親の深さ + 1,
                持ち込むノードの親::列の中(親) if 添字 > 0 => 深さmap.get(&親).map(|親の深さ| 親の深さ + 1).ok_or(合わない)?,
                _ => return Err(合わない.into()),
            };
            if 深さmap.insert(ノード.識別子(), 深さ).is_some() {
                return Err(部分木の持ち込みの確認Error::ゲームオブジェクトの識別子が重なる {
                    ゲームオブジェクト: ノード.識別子()
                }
                .into());
            }
            if let 持ち込むノードの親::列の中(親) = ノード.親() {
                子listmap.entry(親).or_default().push(ノード.識別子());
            }
        }
        check深さ(深さmap.values().copied().max().unwrap_or_default())?;
        Ok(子listmap)
    }
}
