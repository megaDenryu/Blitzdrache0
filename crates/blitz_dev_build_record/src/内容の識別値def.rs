//! @purpose @contract @external @coupled 内容の識別値: ファイルの内容の長さと、内容を畳み込んだ64ビットの値の組。同じ内容は、コンパイラのバージョンやこのクレートを使うプログラムが違っても、必ず同じ識別値になる。
//!
//! 畳み込みは FNV-1a(64ビット)である。標準ライブラリの `DefaultHasher` は、バージョンをまたいで同じ値を出すことを約束しないため使わない。
//! 注意: これは別の回のビルドのファイルや書き換わったファイルとの食い違いを見つけるための値であり、改ざんへの備えではない。意図して同じ値になる別の内容を作ることは防げない。
//! 数百MBのファイルを毎回畳み込むため、ワークスペースの `Cargo.toml` がこのクレートだけ開発中のビルドの最適化の水準を上げている。

use std::fmt;
use std::io::{ErrorKind, Read};

use blitz_file::絶対ファイルパス;

const 畳み込みの開始値: u64 = 0xcbf2_9ce4_8422_2325;
const 畳み込みに掛ける値: u64 = 0x0000_0100_0000_01b3;
const 読み進める一区切りのバイト数: usize = 1 << 20; // 内容を丸ごとメモリへ載せないための、一区切りの大きさ

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct 内容の識別値 {
    長さ: u64,     // 内容のバイト数
    畳んだ値: u64, // 内容を FNV-1a で畳み込んだ値
}

impl 内容の識別値 {
    /// @explain 読み手を最後まで読み、内容の識別値を作る。読み込み器が、書き換えを許さない形で自分で開いたファイルの読み手を受けて計算するメソッドである。
    pub fn try_from読み手(mut 読み手: impl Read) -> std::io::Result<Self> {
        let mut 区切り = vec![0_u8; 読み進める一区切りのバイト数];
        let mut 識別値 = Self::empty();
        loop {
            match 読み手.read(&mut 区切り) {
                Ok(0) => return Ok(識別値),
                Ok(読んだ数) => 識別値 = 識別値.try_apply区切り(&区切り[..読んだ数])?,
                Err(エラー) if エラー.kind() == ErrorKind::Interrupted => {}
                Err(エラー) => return Err(エラー),
            }
        }
    }

    /// @explain @external ファイルを標準ライブラリの既定の形で開き、最後まで読んで内容の識別値を作る。ほかのプロセスが書き換えられる形で開くため、書き換えを許さない必要があるなら `try_from読み手` に自分で開いたファイルの読み手を渡す。
    pub fn try_fromファイル(ファイル: &絶対ファイルパス) -> std::io::Result<Self> {
        Self::try_from読み手(std::fs::File::open(ファイル.外部の道具へ渡すパス())?)
    }

    // @explain 内容が空のときの識別値。読み取りの途中経過の出発点であり、ここへ内容の区切りを順に当てていくと、内容全体の識別値になる。
    fn empty() -> Self {
        Self {
            長さ: 0, 畳んだ値: 畳み込みの開始値
        }
    }

    // @explain 内容の続きの区切りを当てた識別値を返す。長さを u64 に直せないときだけ失敗する。
    fn try_apply区切り(self, 区切り: &[u8]) -> std::io::Result<Self> {
        let 区切りの長さ = u64::try_from(区切り.len()).map_err(|エラー| std::io::Error::new(ErrorKind::InvalidData, エラー))?;
        let 長さ = self.長さ.checked_add(区切りの長さ).ok_or_else(|| std::io::Error::new(ErrorKind::InvalidData, "内容の長さが u64 に収まらない"))?;
        let 畳んだ値 = 区切り.iter().fold(self.畳んだ値, |値, &バイト| (値 ^ u64::from(バイト)).wrapping_mul(畳み込みに掛ける値));
        Ok(Self { 長さ, 畳んだ値 })
    }

    // @explain @contract 表記 `長さ:16桁の16進` を読む。ビルドの記録を読み取る処理だけが呼ぶ。
    pub(crate) fn parse表記(表記: &str) -> Option<Self> {
        let (長さの表記, 値の表記) = 表記.split_once(':')?;
        if 長さの表記.is_empty() || !長さの表記.bytes().all(|字| 字.is_ascii_digit()) {
            return None;
        }
        if 値の表記.len() != 16 || !値の表記.bytes().all(|字| 字.is_ascii_hexdigit()) {
            return None;
        }
        Some(Self {
            長さ: 長さの表記.parse().ok()?,
            畳んだ値: u64::from_str_radix(値の表記, 16).ok()?,
        })
    }
}

impl fmt::Display for 内容の識別値 {
    fn fmt(&self, フォーマッタ: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(フォーマッタ, "{}:{:016x}", self.長さ, self.畳んだ値)
    }
}
