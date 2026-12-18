//! @explain @contract 出したコピーの枠List。出したコピーごとに番号の枠を使い、消した番号を世代を上げて使い回す。
//! 番号と世代と、枠を今使っているかだけを持ち、コピーの中身・プレハブの一覧・要求の列は知らない。ハンドルを作れるのはこの型だけである。

use super::出したコピーのハンドルdef::出したコピーのハンドル;
use super::出したコピーの削除error::出したコピーの削除Error;

#[derive(Debug, Clone)]
struct コピーの枠 {
    番号: u32, // 枠の列の中の位置と同じ値。作るときに32ビットに収まると検査してある
    世代: u32,
    出しているか: bool,
}

/// @explain @contract @purpose 番号を添字にした枠の列と、空いた枠の添字の列。空いた枠は、世代を上げてから使い回す。
/// 世代が32ビットの上限に達した枠は、空いた添字の列へ戻さず使い回さない。古いハンドルが同じ世代で新しいコピーを指すことを防ぐためである。
#[derive(Debug, Clone, Default)]
pub(super) struct 出したコピーの枠List {
    枠list: Vec<コピーの枠>,
    空いた添字list: Vec<usize>,
}

impl 出したコピーの枠List {
    /// @explain @contract 空いた枠があれば世代を上げて使い回し、無ければ新しい枠を足して、使用中にする。新しい枠の添字が32ビットの番号に収まらなければ `None` を返し、何も変えない。
    pub(super) fn 枠を割り当てる(&mut self) -> Option<出したコピーのハンドル> {
        if let Some(添字) = self.空いた添字list.pop() {
            let 枠 = &mut self.枠list[添字];
            枠.世代 += 1;
            枠.出しているか = true;
            return Some(出したコピーのハンドル::new(枠.番号, 枠.世代));
        }
        let 番号 = u32::try_from(self.枠list.len()).ok()?;
        self.枠list.push(コピーの枠 { 番号, 世代: 0, 出しているか: true });
        Some(出したコピーのハンドル::new(番号, 0))
    }

    /// @explain @contract ハンドルの枠を未使用に戻す。ハンドルが今出しているコピーを指していなければ断り、何も変えない。
    pub(super) fn try_枠を解放する(&mut self, ハンドル: 出したコピーのハンドル) -> Result<(), 出したコピーの削除Error> {
        let Some((添字, 枠)) = usize::try_from(ハンドル.番号()).ok().and_then(|添字| self.枠list.get_mut(添字).map(|枠| (添字, 枠))) else {
            return Err(出したコピーの削除Error::この表が出したハンドルでない(ハンドル));
        };
        if 枠.世代 != ハンドル.世代() {
            return Err(出したコピーの削除Error::世代が違う(ハンドル));
        }
        if !枠.出しているか {
            return Err(出したコピーの削除Error::もう消してある(ハンドル));
        }
        枠.出しているか = false;
        if 枠.世代 < u32::MAX {
            self.空いた添字list.push(添字);
        }
        Ok(())
    }
}
