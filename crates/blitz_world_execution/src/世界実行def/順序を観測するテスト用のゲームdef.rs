//! @explain @purpose テストの準備: 固定刻みの順序を観測するためだけのテスト用のゲーム。`ゲームの規則`を実装し、呼ばれた処理を共有の記録へ順に書く。
//! 物理の前の処理は呼ばれるたびに違う値を物理の後へ渡し、物理の後が受けた値と突き合わせられるようにする。

use blitz_engine::アセットの識別子の表記;
use blitz_engine::高さ場::高さ場の読み取り器;
use blitz_game::移動の観測結果;
use blitz_person::{人物の名簿と台本, 置いた人物の名簿};

use super::contract::{ゲーム進行の要約, 世界の形を尋ねる口の実装Error, 刻み結果};
use super::ゲームの規則;
use super::ゲームの規則def::{ゲームの描画への供給, ゲームへの刻み入力, 物理の前の結果, 物理の結果, 物理への要求List};
use super::刻み境界で確定したプレイヤーdef::刻み境界で確定したプレイヤー;
use super::刻み境界で確定した動く個体def::刻み境界で確定した動く個体;
use super::呼ばれた処理def::{テスト用の周期Kind, 呼ばれた処理, 呼ばれた処理の記録};
use super::観測の記録::移動の観測の要約;
use crate::出したコピーの表def::出したコピーの表;
use crate::時間def::固定刻みの番号;
use crate::見せる欄への書き込みcommand::{見せる欄への書き込みCommand, 見せる欄への書き込みError};
use crate::見せる物def::見せる物List;

/// @explain @contract 物理の前の処理が物理の後へ渡す値。`Clone`も`Copy`も持たず、ゲームの契約が課す「渡す値は1度だけ使われる」形に合わせる。
#[derive(Debug, PartialEq, Eq)]
pub(super) struct 物理の前が渡す値(u64);

impl 物理の前が渡す値 {
    fn from通し番号(通し番号: u64) -> Self {
        Self(通し番号)
    }

    fn to通し番号(&self) -> u64 {
        self.0
    }
}

pub(super) struct 順序を観測するテスト用のゲーム {
    記録: 呼ばれた処理の記録,
    物理の前を呼んだ回数: u64,
}

impl 順序を観測するテスト用のゲーム {
    pub(super) fn new(記録: 呼ばれた処理の記録) -> Self {
        Self { 記録, 物理の前を呼んだ回数: 0 }
    }
}

impl ゲームの規則 for 順序を観測するテスト用のゲーム {
    type 周期 = テスト用の周期Kind;
    type 物理の後へ渡す値 = 物理の前が渡す値;

    fn step周期(&mut self, 周期: テスト用の周期Kind, _刻み: &ゲームへの刻み入力<'_>, _出したコピー: &mut 出したコピーの表) {
        self.記録.set呼ばれた処理を末尾へ足す(呼ばれた処理::周期(周期));
    }

    fn try_step物理の前(&mut self, _刻み: &ゲームへの刻み入力<'_>, _物理への要求: &mut 物理への要求List) -> Result<物理の前の結果<物理の前が渡す値>, 世界の形を尋ねる口の実装Error> {
        self.記録.set呼ばれた処理を末尾へ足す(呼ばれた処理::物理の前);
        let 渡す値 = 物理の前が渡す値::from通し番号(self.物理の前を呼んだ回数);
        self.物理の前を呼んだ回数 += 1;
        Ok(物理の前の結果::new(渡す値, 移動の観測結果::移動を行わなかった刻み()))
    }

    fn step物理の後(&mut self, 渡す値: 物理の前が渡す値, _刻み: &ゲームへの刻み入力<'_>, _物理の結果: 物理の結果) -> 刻み結果 {
        self.記録.set呼ばれた処理を末尾へ足す(呼ばれた処理::物理の後(渡す値.to通し番号()));
        刻み結果::継続
    }

    fn to使うプレハブlist(&self) -> Vec<アセットの識別子の表記> {
        Vec::new()
    }

    fn 刻み境界で確定したプレイヤー(&self) -> Option<刻み境界で確定したプレイヤー> {
        None
    }

    fn to描画への供給(&self) -> ゲームの描画への供給 {
        ゲームの描画への供給::new(None, None)
    }

    fn on高さ場を差し替えた(&mut self, _読み口: &高さ場の読み取り器) {}

    // @explain 固定刻みの順序だけを観測するゲームであり、人物を持たない。
    fn calc人物の名簿を差し替えたときの個体数(&self, _名簿: &置いた人物の名簿) -> usize {
        0
    }

    fn on人物の名簿と台本を差し替えた(&mut self, _名簿と台本: 人物の名簿と台本, _読み口: &高さ場の読み取り器) {}

    fn iter刻み境界で確定したプレイヤー以外の動く個体(&self) -> impl Iterator<Item = 刻み境界で確定した動く個体> {
        std::iter::empty()
    }

    fn to進行の要約(&self, _移動の観測: 移動の観測の要約, _終了時の固定刻みの番号: 固定刻みの番号) -> Option<ゲーム進行の要約> {
        None
    }

    fn to見せる物list(&self) -> 見せる物List {
        見せる物List::empty()
    }

    fn try_apply見せる欄への書き込み(&mut self, 命令: &見せる欄への書き込みCommand) -> Result<(), 見せる欄への書き込みError> {
        Err(命令.to物が無いerror())
    }
}
