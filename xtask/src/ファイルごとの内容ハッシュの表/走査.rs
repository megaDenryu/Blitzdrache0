//! ルートの下の全ファイルを辿り、1本ずつ内容ハッシュへ畳む工程。受け取るのはルート、返すのは相対パスから内容ハッシュへの対応表である。
//! 担当するのはファイルシステムを読むことだけであり、何を表から外すか・表をどう比べるかは親の型が持つ。
//!
//! 辿っている途中の対応表を型で持つのは、可変の対応表を参照で自由関数の連鎖へ通さないためである。

use std::collections::BTreeMap;
use std::io::Read;
use std::path::{Path, PathBuf};

use super::表のエラー::内容ハッシュの表のエラー;

const 畳み込みの開始値: u64 = 0xcbf2_9ce4_8422_2325;
const 畳み込みに掛ける値: u64 = 0x0000_0100_0000_01b3;
const 読み取りの一区切りのバイト数: usize = 1 << 20;

// 辿っている途中の対応表。ルートを保持し、相対パスはこのルートから求める。
pub(super) struct 畳み込み途中の対応表 {
    ルート: PathBuf,
    対応表: BTreeMap<PathBuf, u64>,
}

impl 畳み込み途中の対応表 {
    pub(super) fn ルートの下を全部畳む(ルート: &Path) -> Result<BTreeMap<PathBuf, u64>, 内容ハッシュの表のエラー> {
        let mut 途中 = Self {
            ルート: ルート.to_path_buf(),
            対応表: BTreeMap::new(),
        };
        途中.ディレクトリを辿る(ルート)?;
        Ok(途中.対応表)
    }

    fn ディレクトリを辿る(&mut self, ディレクトリ: &Path) -> Result<(), 内容ハッシュの表のエラー> {
        let 一覧 = std::fs::read_dir(ディレクトリ).map_err(|誤り| 内容ハッシュの表のエラー::ディレクトリを開けなかった {
            パス: ディレクトリ.to_path_buf(), 誤り
        })?;
        for 項目 in 一覧 {
            let パス = 項目
                .map_err(|誤り| 内容ハッシュの表のエラー::ディレクトリの走査に失敗した {
                    パス: ディレクトリ.to_path_buf(), 誤り
                })?
                .path();
            if パス.is_dir() {
                self.ディレクトリを辿る(&パス)?;
                continue;
            }
            self.ファイルの中身を畳んで足す(&パス)?;
        }
        Ok(())
    }

    fn ファイルの中身を畳んで足す(&mut self, パス: &Path) -> Result<(), 内容ハッシュの表のエラー> {
        let 相対パス = パス.strip_prefix(&self.ルート).map_err(|_| 内容ハッシュの表のエラー::相対パスを求められなかった { パス: パス.to_path_buf() })?.to_path_buf();
        let mut ファイル = std::fs::File::open(パス).map_err(|誤り| 内容ハッシュの表のエラー::ファイルを開けなかった { パス: パス.to_path_buf(), 誤り })?;
        let mut 区切り = vec![0_u8; 読み取りの一区切りのバイト数];
        let mut 畳んだ値 = 畳み込みの開始値;
        loop {
            let 読み取ったバイト数 = ファイル.read(&mut 区切り).map_err(|誤り| 内容ハッシュの表のエラー::ファイルを読めなかった { パス: パス.to_path_buf(), 誤り })?;
            if 読み取ったバイト数 == 0 {
                break;
            }
            for バイト in 区切り.iter().copied().take(読み取ったバイト数) {
                畳んだ値 ^= u64::from(バイト);
                畳んだ値 = 畳んだ値.wrapping_mul(畳み込みに掛ける値);
            }
        }
        self.対応表.insert(相対パス, 畳んだ値);
        Ok(())
    }
}
