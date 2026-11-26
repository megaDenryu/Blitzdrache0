//! 容れ物の読み手が読むバイト列の出どころ。メモリ上のバイト列と、読むために開いたファイルの2つである。どちらも、まだ読んでいない残りのバイト数を自分で答え、読み取るバイト数が残りに収まるときだけ新しく確保した配列へ読む。今どこまで読んだかは読み元の中だけで1つに管理する。
//! 残りに足りないときは、失敗でなく「足りない」(`None`)を返す。ファイルは開いた時点の長さを全体とし、読む途中でファイルが短くなって終端に達したときも「足りない」にする。容れ物の読み手は、件の途中で足りなければその件を切れた件として捨て、前の件までを採る。
//! メモリの読み元は入出力に失敗しないので、入出力の失敗の型を、値の無い型 `Infallible` にする。ファイルは全部を1つの配列へ読まず、読み取るぶんずつ読む。
//! 参照: `_doc/設計/モデル編集の道具のテクスチャと材質/境目の契約の設計.md`「判断4」の「読み方」。

use std::convert::Infallible;
use std::fs::File;
use std::io::{BufReader, ErrorKind, Read};

use super::to長さのu64;

// 開いたファイルから読むときの読み込みバッファの大きさ。小さな塊を多く並べたファイルでも、読み込みの呼び出しをバッファの大きさごとに1回へまとめる。
const 読み込みバッファのバイト数: usize = 1 << 20;

// 容れ物のバイト列の出どころ。
pub(super) trait 容れ物の読み元 {
    // 読み元を読めなかった入出力の失敗。
    type 入出力Error;
    // まだ読んでいない残りのバイト数。
    fn 残りのバイト数(&self) -> u64;
    // 続きのバイト数ぶんを、新しく確保した配列へ読む。残りに足りなければ、確保せずに Ok(None) を返す。
    fn try_読む(&mut self, バイト数: usize) -> Result<Option<Vec<u8>>, Self::入出力Error>;
}

// メモリ上のバイト列の読み元。
pub(super) struct メモリの読み元<'バイト列> {
    残り: &'バイト列 [u8],
}

impl<'バイト列> メモリの読み元<'バイト列> {
    pub(super) fn fromバイト列(バイト列: &'バイト列 [u8]) -> Self {
        Self { 残り: バイト列 }
    }
}

impl 容れ物の読み元 for メモリの読み元<'_> {
    type 入出力Error = Infallible;

    fn 残りのバイト数(&self) -> u64 {
        to長さのu64(self.残り.len())
    }

    fn try_読む(&mut self, バイト数: usize) -> Result<Option<Vec<u8>>, Infallible> {
        let Some((読んだ, 後の残り)) = self.残り.split_at_checked(バイト数) else {
            return Ok(None);
        };
        self.残り = 後の残り;
        Ok(Some(読んだ.to_vec()))
    }
}

// 読むために開いたファイルの読み元。残りは、開いた時点の長さから読んだバイト数を引いた数である。
pub(super) struct ファイルの読み元 {
    バッファ: BufReader<File>,
    残り: u64,
}

impl ファイルの読み元 {
    pub(super) fn try_fromファイル(ファイル: File) -> std::io::Result<Self> {
        let 残り = ファイル.metadata()?.len();
        Ok(Self {
            バッファ: BufReader::with_capacity(読み込みバッファのバイト数, ファイル),
            残り,
        })
    }
}

impl 容れ物の読み元 for ファイルの読み元 {
    type 入出力Error = std::io::Error;

    fn 残りのバイト数(&self) -> u64 {
        self.残り
    }

    fn try_読む(&mut self, バイト数: usize) -> std::io::Result<Option<Vec<u8>>> {
        let Some(後の残り) = u64::try_from(バイト数).ok().and_then(|バイト数| self.残り.checked_sub(バイト数)) else {
            return Ok(None);
        };
        let mut 読んだ = vec![0u8; バイト数];
        match self.バッファ.read_exact(&mut 読んだ) {
            Ok(()) => {
                self.残り = 後の残り;
                Ok(Some(読んだ))
            }
            Err(エラー) if エラー.kind() == ErrorKind::UnexpectedEof => {
                self.残り = 0; // 開いた後にファイルが短くなった。この後は何も読まない
                Ok(None)
            }
            Err(エラー) => Err(エラー),
        }
    }
}
