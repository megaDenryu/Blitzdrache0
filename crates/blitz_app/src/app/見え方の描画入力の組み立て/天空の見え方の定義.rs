//! 天空の見え方は、時計・露出・焼き上げの継続状態を所有し、1描画のセッションを始める。
//! 各部品は寿命ごとの責務を持つ。視点の履歴は呼び出し側が別に所有する。

#[path = "天空の見え方の定義/描画ごとの見え方の手順.rs"]
mod 描画ごとの見え方の手順;
pub(in crate::app) use 描画ごとの見え方の手順::{時計と露出を進めた描画の手順, 視点を受けて焼き上げ入力を組んだ描画の手順};

use super::世界級の遠景の有無;

use blitz_appearance::{
    天空の時刻と照明, 天空の見え方の構成, 太陽天頂区間の記録, 焼き上げの判定, 空の再現条件, 空中遠近の最遠距離の記録, 自動露出の経過秒の作り方, 自動露出の経過秒源, 見え方の方式の組, 遠方環境の鍵の記録
};
use blitz_engine::time::{世界時刻, 時間倍率};
use blitz_math::秒;
use blitz_render::{ライティング入力, レンダラーエラー};

pub(in crate::app) struct 天空の見え方 {
    構成: 天空の見え方の構成,
    時刻と照明: 天空の時刻と照明,
    焼き上げの判定: 焼き上げの判定,
    自動露出の経過秒源: 自動露出の経過秒源,
}

impl 天空の見え方 {
    pub(in crate::app) fn 生成する(
        見え方: 見え方の方式の組, 初期時刻: Option<世界時刻>, 時間倍率: Option<時間倍率>, 基準ライティング: ライティング入力, 経過秒の作り方: 自動露出の経過秒の作り方
    ) -> Result<Self, レンダラーエラー> {
        let 構成 = 天空の見え方の構成::生成する(見え方.空と照明と露出())?;
        Ok(Self {
            時刻と照明: 構成.空の宣言から天空の時刻と照明を作る(初期時刻, 時間倍率, 基準ライティング),
            構成,
            焼き上げの判定: 焼き上げの判定::新規(),
            自動露出の経過秒源: 自動露出の経過秒源::生成する(経過秒の作り方),
        })
    }

    pub(in crate::app) fn この描画の時計と露出を進める(&mut self, 経過: 秒) -> 時計と露出を進めた描画の手順 {
        self.時刻と照明.進める(経過);
        self.自動露出の経過秒源.進める();
        時計と露出を進めた描画の手順::生成する(self.自動露出の経過秒源.このフレームの経過秒())
    }

    pub(in crate::app) fn 世界級の遠景から距離区分の割り当てを当てる(&mut self, 遠景: 世界級の遠景の有無) {
        if let Some(割り当て) = 遠景.距離区分の割り当ての上書きを選ぶ() {
            self.時刻と照明.距離区分の割り当てを差し替える(割り当て);
        }
    }

    pub(in crate::app) fn 照明問い合わせ契約(&self) -> blitz_render::indirect_lighting::照明問い合わせ契約 {
        self.構成.照明問い合わせ契約()
    }

    pub(in crate::app) fn 影の一辺解像度(&self) -> blitz_render::cascade::影の一辺解像度 {
        self.時刻と照明.基準ライティング().多段設定().解像度()
    }

    pub(in crate::app) fn 基準ライティング(&self) -> ライティング入力 {
        self.時刻と照明.基準ライティング()
    }

    pub(in crate::app) fn ライティング(&self) -> ライティング入力 {
        self.時刻と照明.ライティング()
    }

    pub(in crate::app) fn 自動露出の設定(&self) -> blitz_render::auto_exposure::自動露出の設定 {
        self.構成.自動露出の設定を作る()
    }

    pub(in crate::app) fn 再現条件(&self) -> Option<空の再現条件> {
        self.構成.再現条件(&self.時刻と照明)
    }

    pub(in crate::app) fn 天空状態(&self) -> Option<&blitz_engine::sky::天空状態> {
        self.時刻と照明.天空状態()
    }

    pub(in crate::app) fn 時間帯の方針(&self) -> Option<blitz_engine::sky::空と太陽の設定> {
        self.時刻と照明.時間帯と大気().map(|空| 空.時間帯().方針())
    }

    pub(in crate::app) fn 間引きの刻み(&self) -> blitz_engine::sky::間引きの刻みの設定 {
        self.焼き上げの判定.間引きの刻み()
    }

    pub(in crate::app) fn 遠方環境の鍵の記録(&self) -> &遠方環境の鍵の記録 {
        self.焼き上げの判定.遠方環境の鍵の記録()
    }

    pub(in crate::app) fn 空中遠近の最遠距離の記録(&self) -> &空中遠近の最遠距離の記録 {
        self.焼き上げの判定.空中遠近の最遠距離の記録()
    }

    pub(in crate::app) fn 太陽天頂区間の記録(&self) -> &太陽天頂区間の記録 {
        self.焼き上げの判定.太陽天頂区間の記録()
    }
}
