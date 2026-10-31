//! PEの取り込みの表: 実行ファイルと DLL が取り込む DLL の名前の並び。通常の取り込みの表と、遅延の取り込みの表の2つを持つ。
//!
//! 通常の取り込みは、プロセスの起動時に読み込まれる DLL である。遅延の取り込みは、最初に呼ばれたときに読み込まれる DLL である。
//! どちらに載っていても、実行ファイルがその DLL に依存することに変わりは無い。そのため本番の漏れの検査は、2つの表を両方見る。
//! 表の項目(記述子)は、全部が零の項目で終わる。終わりの項目が無く、ファイルが先に終わる表は、途中で切れた表としてエラーを返す。

use super::dllの名前def::DLLの名前;
use super::peのイメージdef::PEのイメージ;
use super::peの表のparseerrordef::PEの表のparseError;

/// 遅延の取り込みの記述子の属性のうち、アドレスが相対仮想アドレスの形であることを表すビット。
const 相対仮想アドレスの形を表すビット: u32 = 1;

/// 取り込みの記述子の形。通常と遅延で、項目の大きさと、DLLの名前を持つ位置が違う。
#[derive(Clone, Copy)]
enum 記述子の形 {
    通常,
    遅延,
}

impl 記述子の形 {
    /// 表を指すデータディレクトリの番号。
    const fn データディレクトリの番号(self) -> u32 {
        match self {
            Self::通常 => 1,
            Self::遅延 => 13,
        }
    }

    /// 記述子1件の大きさ(バイト)。
    const fn 大きさ(self) -> u64 {
        match self {
            Self::通常 => 20,
            Self::遅延 => 32,
        }
    }

    /// 記述子の先頭から、DLLの名前の相対仮想アドレスまでの距離。
    const fn 名前の位置までの距離(self) -> u64 {
        match self {
            Self::通常 => 12,
            Self::遅延 => 4,
        }
    }

    /// エラーの文言に使う表の名前。
    const fn 表の名前(self) -> &'static str {
        match self {
            Self::通常 => "取り込みの表",
            Self::遅延 => "遅延の取り込みの表",
        }
    }
}

#[derive(Debug)]
pub struct PEの取り込みの表 {
    通常のdll名list: Vec<DLLの名前>,
    遅延のdll名list: Vec<DLLの名前>,
}

impl PEの取り込みの表 {
    /// 通常の取り込みの表に出るDLLの名前。表に並んだ順である。表が無ければ空である。
    pub fn 通常の取り込み(&self) -> &[DLLの名前] {
        &self.通常のdll名list
    }

    /// 遅延の取り込みの表に出るDLLの名前。表に並んだ順である。表が無ければ空である。
    pub fn 遅延の取り込み(&self) -> &[DLLの名前] {
        &self.遅延のdll名list
    }

    pub(super) fn try_fromイメージ(イメージ: &PEのイメージ<'_>) -> Result<Self, PEの表のparseError> {
        Ok(Self {
            通常のdll名list: Self::try_dll名を並べる(イメージ, 記述子の形::通常)?,
            遅延のdll名list: Self::try_dll名を並べる(イメージ, 記述子の形::遅延)?,
        })
    }

    fn try_dll名を並べる(イメージ: &PEのイメージ<'_>, 形: 記述子の形) -> Result<Vec<DLLの名前>, PEの表のparseError> {
        let Some(表のアドレス) = イメージ.try_データディレクトリの相対仮想アドレス(形.データディレクトリの番号())? else {
            return Ok(Vec::new());
        };
        let 読み手 = イメージ.読み手();
        let mut 記述子の位置 = イメージ.try_toファイル上の位置(形.表の名前(), 表のアドレス)?;
        let mut dll名list = Vec::new();
        while !読み手.try_全部が零か(形.表の名前(), 記述子の位置, 形.大きさ())? {
            if matches!(形, 記述子の形::遅延) {
                let 属性 = 読み手.try_parse32ビットの値(形.表の名前(), 記述子の位置)?;
                if 属性 & 相対仮想アドレスの形を表すビット == 0 {
                    return Err(PEの表のparseError::対応しない遅延の取り込みの形 { 属性 });
                }
            }
            let 名前のアドレス = 読み手.try_parse相対仮想アドレス(形.表の名前(), 記述子の位置 + 形.名前の位置までの距離())?;
            let 名前の位置 = イメージ.try_toファイル上の位置("DLLの名前", 名前のアドレス)?;
            dll名list.push(読み手.try_parse零で終わる名前("DLLの名前", 名前の位置)?);
            記述子の位置 += 形.大きさ();
        }
        Ok(dll名list)
    }
}
