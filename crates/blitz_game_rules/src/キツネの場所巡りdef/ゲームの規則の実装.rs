//! @explain @purpose キツネの場所巡りへのトレイト実装を、型の固有のメソッドから分ける。操作・進行段階・移動の順は局所変数の受け渡しで表す。

use blitz_engine::アセットの識別子の表記;
use blitz_engine::高さ場::高さ場の読み取り器;
use blitz_game::プレイヤーの位置と向き;
use blitz_person::{人物の名簿と台本, 置いた人物の名簿};

use super::キツネの場所巡り;
use super::目的地の地表への置き直し;
use super::移動と到達判定の有無kind::移動と到達判定の有無Kind;
use crate::キツネのプレイヤー::キツネのプレイヤーを刻み境界で確定する;
use blitz_world_execution::ゲームが使う名前::出したコピーの表;
use blitz_world_execution::ゲームが使う名前::刻み境界で確定したプレイヤー;
use blitz_world_execution::ゲームが使う名前::刻み境界で確定した動く個体;
use blitz_world_execution::ゲームが使う名前::固定刻みの番号;
use blitz_world_execution::ゲームが使う名前::移動の観測の要約;
use blitz_world_execution::ゲームが使う名前::{ゲームの報告行, ゲーム進行の要約, 世界の形を尋ねる口の実装Error, 刻み結果};
use blitz_world_execution::ゲームが使う名前::{ゲームの描画への供給, ゲームの規則, ゲームへの刻み入力, 周期を持たないKind, 物理の前の結果, 物理の結果, 物理への要求List};
use blitz_world_execution::ゲームが使う名前::{見せる欄への書き込みCommand, 見せる欄への書き込みError, 見せる物List};

impl ゲームの規則 for キツネの場所巡り {
    type 周期 = 周期を持たないKind;
    type 物理の後へ渡す値 = 移動と到達判定の有無Kind;

    fn step周期(&mut self, 周期: 周期を持たないKind, _刻み: &ゲームへの刻み入力<'_>, _出したコピー: &mut 出したコピーの表) {
        match 周期 {}
    }

    fn try_step物理の前(&mut self, 刻み: &ゲームへの刻み入力<'_>, _物理への要求: &mut 物理への要求List) -> Result<物理の前の結果<移動と到達判定の有無Kind>, 世界の形を尋ねる口の実装Error> {
        let 意図 = self.calc操作の意図(刻み);
        let 状態遷移後 = self.状態.apply進行の操作(&意図.進行の操作());
        let (次の状態, 結果) = self.try_移動を行って状態と物理の前の結果を返す(状態遷移後, &意図, 刻み);
        self.状態 = 次の状態;
        結果
    }

    fn step物理の後(&mut self, 渡す値: 移動と到達判定の有無Kind, _刻み: &ゲームへの刻み入力<'_>, _物理の結果: 物理の結果) -> 刻み結果 {
        match 渡す値 {
            移動と到達判定の有無Kind::移動と到達判定あり => {
                self.状態 = self.状態.目的地への到達を判定して場所巡りの進行を進めた状態を返す(&self.道順);
            }
            移動と到達判定の有無Kind::移動と到達判定なし => {}
        }
        刻み結果::from終了が決まったか(self.状態.終了が決まったか())
    }

    fn to使うプレハブlist(&self) -> Vec<アセットの識別子の表記> {
        Vec::new()
    }

    fn 刻み境界で確定したプレイヤー(&self) -> Option<刻み境界で確定したプレイヤー> {
        let 位置と向き = プレイヤーの位置と向き::new(self.状態.プレイヤーの大域位置(), self.状態.プレイヤーの向き());
        Some(キツネのプレイヤーを刻み境界で確定する(位置と向き))
    }

    fn to描画への供給(&self) -> ゲームの描画への供給 {
        ゲームの描画への供給::new(Some(self.to画面の表示内容()), Some(self.状態.プレイヤーの移動状態()))
    }

    fn on高さ場を差し替えた(&mut self, 読み口: &高さ場の読み取り器) {
        self.道順 = 目的地の地表への置き直し::calc地表へ置き直した道順(&self.道順, 読み口);
        let 高さ = 読み口.calc大域の水平位置の地表高さ(self.状態.プレイヤーの大域位置());
        let 足元の地面の高さ = blitz_world_execution::ゲームが使う名前::地面の高さ::足元の地面の高さへ写す(高さ);
        self.状態 = self.状態.apply足元の地面の高さ(足元の地面の高さ);
    }

    // @explain @contract キツネの場所巡りは人物を持たないゲームであり、名簿を受け取ってもプレイヤー以外の動く個体を答えず、差し替えても何もしない。
    fn calc人物の名簿を差し替えたときの個体数(&self, _名簿: &置いた人物の名簿) -> usize {
        0
    }

    fn on人物の名簿と台本を差し替えた(&mut self, _名簿と台本: 人物の名簿と台本, _読み口: &高さ場の読み取り器) {}

    fn iter刻み境界で確定したプレイヤー以外の動く個体(&self) -> impl Iterator<Item = 刻み境界で確定した動く個体> {
        std::iter::empty()
    }

    fn to進行の要約(&self, 移動の観測: 移動の観測の要約, 終了時の固定刻みの番号: 固定刻みの番号) -> Option<ゲーム進行の要約> {
        Some(ゲーム進行の要約::new(
            self.操作の出どころ.キツネの場所巡りの表示名().to_owned(),
            終了時の固定刻みの番号,
            vec![
                ゲームの報告行::from見出し("最後の進行段階".to_owned()).with値(self.状態.進行段階().呼び名().to_owned()),
                ゲームの報告行::from見出し("到達済みの目的地".to_owned()).with値(format!("{} / {}", self.状態.場所巡り().到達済みの目的地数(), self.道順.目的地の総数())),
            ],
            self.状態.プレイヤーの大域位置(),
            self.状態.プレイヤーの移動状態(),
            移動の観測,
        ))
    }

    fn to見せる物list(&self) -> 見せる物List {
        #[cfg(feature = "editor")]
        {
            self.状態.to見せる物list(&self.道順)
        }
        #[cfg(not(feature = "editor"))]
        {
            見せる物List::empty()
        }
    }

    fn try_apply見せる欄への書き込み(&mut self, 命令: &見せる欄への書き込みCommand) -> Result<(), 見せる欄への書き込みError> {
        #[cfg(feature = "editor")]
        {
            self.状態 = self.状態.try_apply見せる欄への書き込み(&self.道順, 命令)?;
            Ok(())
        }
        #[cfg(not(feature = "editor"))]
        {
            Err(命令.to物が無いerror())
        }
    }
}
