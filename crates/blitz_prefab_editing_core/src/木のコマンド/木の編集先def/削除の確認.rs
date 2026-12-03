// 削除の確認: 部分木を消すコマンドと、コンポーネントを外すコマンドの確認。受け取るのはコマンドの値、返すのは木の書き換えか断る理由である。
// どちらも形を指すゲームオブジェクトが無くなりうる操作である。どのゲームオブジェクトからも指されなくなった形を形Mapから消す出し入れ(判断4の5)は、組み立てを閉じるときに求める。

use super::木の編集先;
use crate::木のコマンド::{木の書き換え, 木の書き換えの組み立て};
use crate::{ゲームオブジェクト, ゲームオブジェクトの識別子, コンポーネントKind, 木のコマンドの確認Error};

impl 木の編集先<'_> {
    pub(super) fn check部分木を消す(&self, 部分木の根: ゲームオブジェクトの識別子) -> Result<木の書き換え, 木のコマンドの確認Error> {
        let (_, 親) = self.try_find根でないノードと親(部分木の根)?;
        let 親のノード = self.try_findノード(親)?;
        let mut 組み立て = 木の書き換えの組み立て::default();
        組み立て.setノード(親, 親のノード.with子list(親のノード.子list().iter().copied().filter(|子| *子 != 部分木の根).collect()));
        for 識別子 in self.木.calc部分木の識別子list(部分木の根) {
            組み立て.setノードを消す(識別子);
        }
        Ok(self.into書き換え(組み立て))
    }

    pub(super) fn checkコンポーネントを外す(&self, 識別子: ゲームオブジェクトの識別子, 種類: &コンポーネントKind) -> Result<木の書き換え, 木のコマンドの確認Error> {
        let (ノード, transform付き) = self.try_find_transform付きのノード(識別子)?;
        let 外した後 = transform付き.コンポーネントlist().find種類を外したlist(種類).ok_or_else(|| 木のコマンドの確認Error::コンポーネントが無い {
            ゲームオブジェクト: 識別子,
            種類: 種類.clone(),
        })?;
        let mut 組み立て = 木の書き換えの組み立て::default();
        組み立て.setノード(識別子, ノード.withゲームオブジェクト(ゲームオブジェクト::Transform付き(transform付き.withコンポーネントlist(外した後))));
        Ok(self.into書き換え(組み立て))
    }
}
