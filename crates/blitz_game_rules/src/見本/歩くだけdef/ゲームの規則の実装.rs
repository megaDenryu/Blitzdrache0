//! @explain @purpose 歩くだけに`ゲームの規則`を実装する。トレイトの実装は型自身の固有のメソッドと分ける(外部トレイトの実装の分離)。
//! 周期は`周期を持たないKind`、物理の後へ渡す値は`()`である。物理の前の処理が操作の意図を写して移動し、物理の後の処理は何もせず続ける。

use crate::ゲームの操作意図def::ゲームの操作意図;
use blitz_engine::アセットの識別子の表記;
use blitz_engine::高さ場::高さ場の読み取り器;
use blitz_person::{人物の名簿と台本, 置いた人物の名簿};

use super::歩くだけ;
use super::歩くだけのゲーム::歩くだけのゲームの状態;
use crate::キツネのプレイヤー::キツネのプレイヤーを刻み境界で確定する;
use blitz_world_execution::ゲームが使う名前::出したコピーの表;
use blitz_world_execution::ゲームが使う名前::刻み境界で確定したプレイヤー;
use blitz_world_execution::ゲームが使う名前::刻み境界で確定した動く個体;
use blitz_world_execution::ゲームが使う名前::固定刻みの番号;
use blitz_world_execution::ゲームが使う名前::地面の高さ;
use blitz_world_execution::ゲームが使う名前::移動の観測の要約;
use blitz_world_execution::ゲームが使う名前::{ゲームの描画への供給, ゲームの規則, ゲームへの刻み入力, 周期を持たないKind, 物理の前の結果, 物理の結果, 物理への要求List};
use blitz_world_execution::ゲームが使う名前::{ゲーム進行の要約, 世界の形を尋ねる口の実装Error, 刻み結果};
use blitz_world_execution::ゲームが使う名前::{見せる欄への書き込みCommand, 見せる欄への書き込みError, 見せる物List};

impl ゲームの規則 for 歩くだけ {
    type 周期 = 周期を持たないKind;
    type 物理の後へ渡す値 = ();

    fn step周期(&mut self, 周期: 周期を持たないKind, _刻み: &ゲームへの刻み入力<'_>, _出したコピー: &mut 出したコピーの表) {
        match 周期 {}
    }

    // @purpose 物理への要求は、要求の種類がまだ無いため書かない。
    fn try_step物理の前(&mut self, 刻み: &ゲームへの刻み入力<'_>, _物理への要求: &mut 物理への要求List) -> Result<物理の前の結果<()>, 世界の形を尋ねる口の実装Error> {
        let 意図 = ゲームの操作意図::from適用の方式を通した操作入力(刻み.to適用の方式を通した操作入力());
        let 観測 = self.try_プレイヤーを胴体の移動の命令の組で動かす(&意図.胴体の移動の命令の組(), 刻み)?;
        Ok(物理の前の結果::new((), 観測))
    }

    // @purpose 目的地を持たず終了も決めないため、物理の結果は読まない。
    fn step物理の後(&mut self, _渡す値: (), _刻み: &ゲームへの刻み入力<'_>, _物理の結果: 物理の結果) -> 刻み結果 {
        刻み結果::継続
    }

    fn to使うプレハブlist(&self) -> Vec<アセットの識別子の表記> {
        Vec::new()
    }

    fn 刻み境界で確定したプレイヤー(&self) -> Option<刻み境界で確定したプレイヤー> {
        Some(キツネのプレイヤーを刻み境界で確定する(self.プレイヤーの位置と向き()))
    }

    // @explain 画面へ重ねる表示内容は持たない。
    fn to描画への供給(&self) -> ゲームの描画への供給 {
        ゲームの描画への供給::new(None, Some(self.プレイヤーの移動状態()))
    }

    // @contract @purpose @see 高さ場の点参照で足元を地表へ置くのは、高さ場を渡すこの置き直しの1箇所だけである。毎刻みの接地は掃引による接地判定が決める
    // (`_doc/設計/キャラクターの移動とカメラ.md`「判断5」)。置き直しを残すのは、世界の中心へ置き直した直後の足元が地表より下にあると、
    // 胴体が地面の中から始まり、掃引しても一歩も動かせなくなるためである。中心が無いのは高さ場を持たない世界だけであり、その世界では位置を動かさない。
    fn on高さ場を差し替えた(&mut self, 読み口: &高さ場の読み取り器) {
        if let Some(中心) = 読み口.世界の中心の水平位置() {
            self.状態 = 歩くだけのゲームの状態::from出発地点と出発時の向き(中心, self.状態.プレイヤーの位置と向き().向き());
        }
        let 高さ = 読み口.calc大域の水平位置の地表高さ(self.状態.プレイヤーの位置と向き().大域位置());
        self.状態 = self.状態.apply足元の地面の高さ(地面の高さ::足元の地面の高さへ写す(高さ));
    }

    // @contract 歩くだけは人物を持たないゲームであり、名簿を受け取ってもプレイヤー以外の動く個体を答えず、差し替えても何もしない。
    fn calc人物の名簿を差し替えたときの個体数(&self, _名簿: &置いた人物の名簿) -> usize {
        0
    }

    fn on人物の名簿と台本を差し替えた(&mut self, _名簿と台本: 人物の名簿と台本, _読み口: &高さ場の読み取り器) {}

    fn iter刻み境界で確定したプレイヤー以外の動く個体(&self) -> impl Iterator<Item = 刻み境界で確定した動く個体> {
        std::iter::empty()
    }

    // @explain 報告する対象を持たない。
    fn to進行の要約(&self, _移動の観測: 移動の観測の要約, _終了時の固定刻みの番号: 固定刻みの番号) -> Option<ゲーム進行の要約> {
        None
    }

    fn to見せる物list(&self) -> 見せる物List {
        #[cfg(feature = "editor")]
        {
            self.to今の状態の見せる物list()
        }
        #[cfg(not(feature = "editor"))]
        {
            見せる物List::empty()
        }
    }

    fn try_apply見せる欄への書き込み(&mut self, 命令: &見せる欄への書き込みCommand) -> Result<(), 見せる欄への書き込みError> {
        #[cfg(feature = "editor")]
        {
            self.try_apply状態への書き込み(命令)
        }
        #[cfg(not(feature = "editor"))]
        {
            Err(命令.to物が無いerror())
        }
    }
}
