//! DLL の入口の呼び出しと一覧を所有する公開の資源。入口の値そのものは貸さない。

use crate::dllに属する値def::DLLに属する値;
use crate::dllの世界実行def::DLLの世界実行;
use crate::dllの持ち主def::DLLの持ち主;
use crate::照合済みのゲームdlldef::照合済みのゲームDLL;
use crate::{panicの後始末, ゲームのDLLの操作Error};
use blitz_world_execution::ホストが使う名前::{ゲームのDLLの入口, ゲーム操作の適用の方式, 世界実行の入口, 再生の選択肢List, 再生の選択肢の名前, 動く個体の描画先};
use std::any::Any;

/// 同じビルドであることを確かめて読み込んだ、入口と一覧と DLL の寿命を持つ資源。
pub struct 読み込んだゲームのDLL {
    入口: DLLに属する値<Box<dyn ゲームのDLLの入口>>,
    選択肢list: 再生の選択肢List,
}

impl 読み込んだゲームのDLL {
    /// 動いているエディターの隣の記録を読み、ファイルを照合してからゲームの DLL を読み込む。
    pub fn try_from置き場() -> Result<Self, ゲームのDLLの操作Error> {
        DLLの持ち主::check読み込めること()?;
        let 持ち主 = DLLの持ち主::try_from照合済み(照合済みのゲームDLL::try_new()?)?;
        let 関数 = 持ち主.try_入口の関数()?;
        let 入口 = DLLに属する値::from値と持ち主(関数.try_呼び出す(|関数| 関数())?, 持ち主);
        let 選択肢list = 入口.try_呼び出す(|入口| 入口.再生の選択肢list())?;
        Ok(Self { 入口, 選択肢list })
    }

    /// 読み込み時にゲームから受け取った、所有する名前と説明の一覧を貸す。
    pub fn 再生の選択肢list(&self) -> &再生の選択肢List {
        &self.選択肢list
    }

    /// ゲームの世界実行を作り、中身を捨てるまで DLL を保つホスト側の包みで返す。
    pub fn try_世界実行を作る(
        &self, 選択肢: &再生の選択肢の名前, 操作の適用の方式: ゲーム操作の適用の方式, 描画先: 動く個体の描画先
    ) -> Result<Box<dyn 世界実行の入口>, ゲームのDLLの操作Error> {
        DLLの持ち主::check読み込めること()?;
        let 世界実行 = self
            .入口
            .try_呼び出す(|入口| 入口.try_世界実行を作る(選択肢, 操作の適用の方式, 描画先))?
            .map_err(|理由| ゲームのDLLの操作Error::選択肢 { 理由: 理由.to_string() })?;
        Ok(Box::new(DLLの世界実行::from中身(DLLに属する値::from値と持ち主(世界実行, self.入口.持ち主()))))
    }

    /// 呼び出し側が捕まえたゲームのpanicの本文をホストへコピーし、DLLを保って中身を捨てる。後始末がpanicした場合はDLLを残して以後の読み込みを断る。
    /// `try_外す` より前に呼ぶ。中身を持ったまま外すと、DLL が外れた後に中身を捨てる関数を呼ぶ。
    pub fn try_panicの本文へコピーして捨てる(&self, 中身: Box<dyn Any + Send>) -> Result<String, ゲームのDLLの操作Error> {
        panicの後始末::try_本文へコピーして捨てる(中身, &self.入口.持ち主())
    }

    /// 入口を先に捨てて持ち主を手放す。世界実行が残っていれば最後の世界実行の破棄まで DLL を保つ。
    pub fn try_外す(self) -> Result<(), ゲームのDLLの操作Error> {
        self.入口.try_外す()
    }
}
