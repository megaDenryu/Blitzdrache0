//! @explain 生成と破棄の予約がIDの発行と取消しを担当する。反映前検査を通過した後の反映開始時に生成を適用し、破棄リストを反映処理へ渡して最後に適用する。
//! 列は反映と取消しのたびに `drain` で空にし、確保した容量を次の予約のために残す。

use super::{構造変更の反映の結果, 構造変更の反映の途中, 構造変更の反映前検査};
use crate::{ゲーム世界の実行時個体ID, 個体の生存状態, 生存台帳};

/// @explain 反映の境界まで保持する個体の生成と破棄の予約。
#[derive(Default)]
pub struct 個体の生成と破棄の予約 {
    生成を予約した個体list: Vec<ゲーム世界の実行時個体ID>,
    破棄を予約した個体list: Vec<ゲーム世界の実行時個体ID>,
}

impl 個体の生成と破棄の予約 {
    pub fn new() -> Self {
        Self::default()
    }

    /// @explain IDを発行して生成を積む。個体は反映まで反映待ちである。
    pub fn 個体の生成を予約する(&mut self, 生存台帳: &mut 生存台帳) -> ゲーム世界の実行時個体ID {
        let 個体 = 生存台帳.実行時個体idを発行する();
        self.生成を予約した個体list.push(個体);
        個体
    }

    /// @explain 破棄を積む。失効した個体も受け付け、反映が捨てて数える。
    pub fn 破棄を予約する(&mut self, 個体: ゲーム世界の実行時個体ID) {
        self.破棄を予約した個体list.push(個体);
    }

    /// @explain 破棄を予約したうち、まだ失効していない個体を予約の順で返す。
    pub fn iter破棄される個体<'a>(&'a self, 生存台帳: &'a 生存台帳) -> impl Iterator<Item = ゲーム世界の実行時個体ID> + 'a {
        self.破棄を予約した個体list.iter().copied().filter(|個体| 生存台帳.個体の生存状態(*個体) != 個体の生存状態::失効)
    }

    /// @explain @contract 反映前検査を始める。呼び出し側は、型ごとの検査を全部通してから、検査の `反映を始める` へ進む。
    pub fn 反映前検査を始める<'a>(&'a mut self, 生存台帳: &'a mut 生存台帳) -> 構造変更の反映前検査<'a> {
        構造変更の反映前検査::from生成と破棄の予約と生存台帳(self, 生存台帳)
    }

    /// @explain @contract 生成を適用し(反映済みにし)、破棄の列を貸した反映の途中を返す。反映前検査だけが呼ぶ。呼び出し側は全格納先へ適用してから必ず終える。
    pub(super) fn 反映を始める<'a>(&'a mut self, 生存台帳: &'a mut 生存台帳) -> 構造変更の反映の途中<'a> {
        let mut 結果 = 構造変更の反映の結果::default();
        for 個体 in self.生成を予約した個体list.drain(..) {
            match 生存台帳.try_個体を反映済みにする(個体) {
                Ok(()) => 結果.生成を数える(),
                Err(_失効か反映済み) => 結果.捨てたものを数える(),
            }
        }
        構造変更の反映の途中::from生成を適用した後の状態(生存台帳, &mut self.破棄を予約した個体list, 結果)
    }

    /// @explain 生成で発行したIDを失効させ、全命令を取り消す。予約は再利用できる。
    pub fn 積んだ命令を取り消す(&mut self, 生存台帳: &mut 生存台帳) {
        for 個体 in self.生成を予約した個体list.drain(..) {
            // @purpose 別の予約で既に失効したIDも、取消し後の状態を満たしている。
            let _破棄の結果 = 生存台帳.try_個体を破棄する(個体);
        }
        self.破棄を予約した個体list.clear();
    }

    pub fn 積んだ命令の件数(&self) -> usize {
        self.生成を予約した個体list.len() + self.破棄を予約した個体list.len()
    }
}

impl Drop for 個体の生成と破棄の予約 {
    fn drop(&mut self) {
        assert!(std::thread::panicking() || self.積んだ命令の件数() == 0, "反映も取消しも通っていない個体の生成と破棄の予約を捨てた");
    }
}
