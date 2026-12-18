//! @explain @contract @see 生存台帳: 実行時個体IDを発行し、その個体が生存・反映待ち・失効のどれであるかをO(1)で答える台帳。
//! 実行時個体IDを作れるのはこの型だけであり、添字と世代の組を外から組み立て直す経路を持たない。
//!
//! 注意: 破棄したスロットは世代を1つ進めてから空き列へ戻す。進められなかったスロット(世代が上限)は
//! 戻さないため、古いIDが新しい個体へ当たることがない。
//! 参照: `_doc/設計/ゲーム世界の個体群の基盤.md`「判断2」。

#[cfg(test)]
#[path = "生存台帳def/生存台帳tests.rs"]
mod 生存台帳tests;

use super::{
    ゲーム世界の実行時個体id::ゲーム世界の実行時個体ID, 個体の生存状態def::個体の生存状態, 生存台帳のスロットdef::スロットの再利用の可否, 生存台帳のスロットdef::生存台帳のスロット, 生存台帳の書き換えerror::生存台帳の書き換えError
};

/// @explain 実行時個体IDの発行と、その個体の生存状態の判定を担う台帳。`Default` は `new` と同じ空の台帳を作る。
#[derive(Default)]
pub struct 生存台帳 {
    スロットlist: Vec<生存台帳のスロット>,
    空きスロットの添字list: Vec<u32>,
    生存している個体の数: usize,
}

impl 生存台帳 {
    /// @purpose 格納先の組のマクロと手で書いた見本の世界が、最初の生存台帳を作るための入口。
    // @contract @purpose 注意: 利用者が台帳を新しい台帳へ入れ替えると同じ世代のIDが再発行される。`new` を公開する以上この経路は塞げないため、`Default` も付け、`Clone` は付けない。
    #[doc(hidden)]
    pub fn new() -> Self {
        Self::default()
    }

    pub(in crate::本体) fn 実行時個体idを発行する(&mut self) -> ゲーム世界の実行時個体ID {
        let Some(添字) = self.空きスロットの添字list.pop() else {
            return self.スロットを1つ増やして発行する();
        };
        let Some(スロット) = self.findスロットmut(添字) else {
            panic!("空き列の添字{添字}がスロットlistに無い(空き列は破棄したスロットの添字だけを持つ)")
        };
        スロット.反映待ちで再利用する();
        ゲーム世界の実行時個体ID::new(添字, スロット.世代())
    }

    pub(in crate::本体) fn try_個体を反映済みにする(&mut self, 個体: ゲーム世界の実行時個体ID) -> Result<(), 生存台帳の書き換えError> {
        let Some(スロット) = self.find世代が一致するスロットmut(個体) else {
            return Err(生存台帳の書き換えError::失効した個体を反映済みにしようとした(個体));
        };
        match スロット.生存状態() {
            個体の生存状態::反映待ち => スロット.反映済みにする(),
            個体の生存状態::生存 => return Err(生存台帳の書き換えError::既に反映済みの個体を反映済みにしようとした(個体)),
            個体の生存状態::失効 => return Err(生存台帳の書き換えError::失効した個体を反映済みにしようとした(個体)),
        }
        self.生存している個体の数 += 1;
        Ok(())
    }

    pub(in crate::本体) fn try_個体を破棄する(&mut self, 個体: ゲーム世界の実行時個体ID) -> Result<(), 生存台帳の書き換えError> {
        let Some(スロット) = self.find世代が一致するスロットmut(個体) else {
            return Err(生存台帳の書き換えError::失効した個体を破棄しようとした(個体));
        };
        let 反映済みだったか = match スロット.生存状態() {
            個体の生存状態::生存 => true,
            個体の生存状態::反映待ち => false,
            個体の生存状態::失効 => return Err(生存台帳の書き換えError::失効した個体を破棄しようとした(個体)),
        };
        let 再利用の可否 = スロット.失効させて世代を進める();
        match 再利用の可否 {
            スロットの再利用の可否::再利用してよい => self.空きスロットの添字list.push(個体.スロットの添字()),
            スロットの再利用の可否::世代が上限に達した => {}
        }
        if 反映済みだったか {
            self.生存している個体の数 -= 1;
        }
        Ok(())
    }

    /// @explain 実行時個体IDが指す個体の生存状態を答える。世代が一致しないIDには失効を返す。
    pub fn 個体の生存状態(&self, 個体: ゲーム世界の実行時個体ID) -> 個体の生存状態 {
        match self.findスロット(個体.スロットの添字()) {
            Some(スロット) if スロット.世代() == 個体.世代() => スロット.生存状態(),
            _ => 個体の生存状態::失効,
        }
    }

    /// @explain 反映済みで生存している個体の数。反映待ちの個体は数えない。
    pub fn 生存している個体の数(&self) -> usize {
        self.生存している個体の数
    }

    /// @explain これまでに確保したスロットの総数。破棄して空き列へ戻したスロットも数える。
    pub fn スロットの総数(&self) -> usize {
        self.スロットlist.len()
    }

    #[cfg(test)]
    pub(crate) fn from世代のスロット1つ(世代: u32) -> Self {
        Self {
            スロットlist: vec![生存台帳のスロット::from世代(世代)],
            空きスロットの添字list: Vec::new(),
            生存している個体の数: 0,
        }
    }

    fn スロットを1つ増やして発行する(&mut self) -> ゲーム世界の実行時個体ID {
        let Ok(添字) = u32::try_from(self.スロットlist.len()) else {
            panic!("スロットの総数がu32の範囲を超えた(実行時個体IDの添字はu32で持つ)")
        };
        let スロット = 生存台帳のスロット::new();
        let 世代 = スロット.世代();
        self.スロットlist.push(スロット);
        ゲーム世界の実行時個体ID::new(添字, 世代)
    }

    fn findスロット(&self, 添字: u32) -> Option<&生存台帳のスロット> {
        usize::try_from(添字).ok().and_then(|位置| self.スロットlist.get(位置))
    }

    fn findスロットmut(&mut self, 添字: u32) -> Option<&mut 生存台帳のスロット> {
        usize::try_from(添字).ok().and_then(|位置| self.スロットlist.get_mut(位置))
    }

    fn find世代が一致するスロットmut(&mut self, 個体: ゲーム世界の実行時個体ID) -> Option<&mut 生存台帳のスロット> {
        self.findスロットmut(個体.スロットの添字()).filter(|スロット| スロット.世代() == 個体.世代())
    }
}
