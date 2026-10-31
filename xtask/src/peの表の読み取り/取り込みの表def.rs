//! PEの取り込みの表: 実行ファイルと DLL が取り込む DLL の名前の並び。通常の取り込みの表だけを読む。
//!
//! 通常の取り込みは、プロセスの起動時に読み込まれる DLL である。最初に呼ばれたときに読み込まれる遅延の取り込みの表は、読まない。
//! 表の項目(記述子)は、全部が零の項目で終わる。終わりの項目が無く、ファイルが先に終わる表は、途中で切れた表としてエラーを返す。

use super::dllの名前def::DLLの名前;
use super::peのイメージdef::PEのイメージ;
use super::peの表のparseerrordef::PEの表のparseError;

/// 取り込みの表を指すデータディレクトリの番号。
const データディレクトリの番号: u32 = 1;
/// 取り込みの記述子1件の大きさ(バイト)。
const 記述子の大きさ: u64 = 20;
/// 記述子の先頭から、DLLの名前の相対仮想アドレスまでの距離。
const 名前の位置までの距離: u64 = 12;
/// エラーの文言に使う表の名前。
const 表の名前: &str = "取り込みの表";

#[derive(Debug)]
pub struct PEの取り込みの表 {
    通常のdll名list: Vec<DLLの名前>,
}

impl PEの取り込みの表 {
    /// 通常の取り込みの表に出るDLLの名前。表に並んだ順である。表が無ければ空である。
    pub fn 通常の取り込み(&self) -> &[DLLの名前] {
        &self.通常のdll名list
    }

    pub(super) fn try_fromイメージ(イメージ: &PEのイメージ<'_>) -> Result<Self, PEの表のparseError> {
        Ok(Self {
            通常のdll名list: Self::try_dll名を並べる(イメージ)?,
        })
    }

    fn try_dll名を並べる(イメージ: &PEのイメージ<'_>) -> Result<Vec<DLLの名前>, PEの表のparseError> {
        let Some(表のアドレス) = イメージ.try_データディレクトリの相対仮想アドレス(データディレクトリの番号)? else {
            return Ok(Vec::new());
        };
        let 読み手 = イメージ.読み手();
        let mut 記述子の位置 = イメージ.try_toファイル上の位置(表の名前, 表のアドレス)?;
        let mut dll名list = Vec::new();
        while !読み手.try_全部が零か(表の名前, 記述子の位置, 記述子の大きさ)? {
            let 名前のアドレス = 読み手.try_parse相対仮想アドレス(表の名前, 記述子の位置 + 名前の位置までの距離)?;
            let 名前の位置 = イメージ.try_toファイル上の位置("DLLの名前", 名前のアドレス)?;
            dll名list.push(読み手.try_parse零で終わる名前("DLLの名前", 名前の位置)?);
            記述子の位置 += 記述子の大きさ;
        }
        Ok(dll名list)
    }
}
