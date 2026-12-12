//! 出したコピーの枠List。出したコピーを番号の枠に入れ、消した番号を世代を上げて使い回す。
//! 番号と世代の管理だけを持ち、プレハブの一覧と要求の列は知らない。ハンドルを作れるのはこの型だけである。

use super::出したコピーdef::出したコピー;
use super::出したコピーのハンドルdef::出したコピーのハンドル;
use super::出したコピーの削除error::出したコピーの削除Error;

/// 1つの番号の枠。今の世代と、今のコピー(消してあれば無い)を持つ。
#[derive(Debug, Clone)]
struct コピーの枠 {
    世代: u32,
    コピー: Option<出したコピー>,
}

/// 番号が添字の枠の列と、空いた枠の添字の列。空いた枠は、世代を上げてから使い回す。
/// 世代が32ビットの上限に達した枠は、空いた添字の列へ戻さず使い回さない。古いハンドルが同じ世代で新しいコピーを指すことを防ぐためである。
#[derive(Debug, Clone, Default)]
pub(super) struct 出したコピーの枠List {
    枠list: Vec<コピーの枠>,
    空いた添字list: Vec<usize>,
}

impl 出したコピーの枠List {
    /// 空いた枠があれば世代を上げて使い回し、無ければ新しい枠を足して、コピーを入れる。枠の添字が32ビットの番号に収まらなければ `None` を返し、何も変えない。
    pub(super) fn try_入れる(&mut self, コピー: 出したコピー) -> Option<出したコピーのハンドル> {
        if let Some(&添字) = self.空いた添字list.last() {
            let 番号 = u32::try_from(添字).ok()?;
            self.空いた添字list.pop();
            let 枠 = &mut self.枠list[添字];
            枠.世代 += 1;
            枠.コピー = Some(コピー);
            return Some(出したコピーのハンドル::new(番号, 枠.世代));
        }
        let 番号 = u32::try_from(self.枠list.len()).ok()?;
        self.枠list.push(コピーの枠 { 世代: 0, コピー: Some(コピー) });
        Some(出したコピーのハンドル::new(番号, 0))
    }

    /// ハンドルのコピーを外して返す。ハンドルが今のコピーを指していなければ断り、何も変えない。
    pub(super) fn try_外す(&mut self, ハンドル: 出したコピーのハンドル) -> Result<出したコピー, 出したコピーの削除Error> {
        let Some((添字, 枠)) = usize::try_from(ハンドル.番号()).ok().and_then(|添字| self.枠list.get_mut(添字).map(|枠| (添字, 枠))) else {
            return Err(出したコピーの削除Error::この表が出したハンドルでない(ハンドル));
        };
        if 枠.世代 != ハンドル.世代() {
            return Err(出したコピーの削除Error::世代が違う(ハンドル));
        }
        let Some(コピー) = 枠.コピー.take() else {
            return Err(出したコピーの削除Error::もう消してある(ハンドル));
        };
        if 枠.世代 < u32::MAX {
            self.空いた添字list.push(添字);
        }
        Ok(コピー)
    }
}
