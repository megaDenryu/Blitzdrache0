//! @explain @coupled @purpose 布の彩色の区間と、その確認。区間は`blitz_sim::拘束グラフ::色の区間`のコピーであり、値だけを運ぶ
//! (blitz_renderはblitz_simに依存しないため型を共有しない)。
//! 色の数に上限を置くのは、布が1刻みに積むパスの数がこの値から決まり、パス別GPU計測のクエリプールの容量が
//! その上限から決まるためである。上限を越えた素材は生成で拒む。

use super::{布の彩色の確認Error, 布の距離拘束の確認Error};

/// @coupled @purpose 布の彩色の色の数の上限。現在の布の格子(一辺32)は9色であり、格子の列の貪欲な彩色が9を超えないことを
/// blitz_simの検査が固定している。余裕を持たせるのは、一辺の変更で色が1つ2つ増えても素材の生成が落ちないようにするためである。
pub const 布の彩色の色数上限: u32 = 12;

pub(super) const 拘束1件のバイト数: usize = 16;

/// @explain 彩色の1色が占める、拘束の並びの中の連続した区間。GPUの計算の発行1回分であり、プッシュ定数で運ぶ。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct 布の彩色の区間 {
    開始: u32,
    本数: u32,
}

impl 布の彩色の区間 {
    pub fn new(開始: u32, 本数: u32) -> Self {
        Self { 開始, 本数 }
    }

    pub fn 開始(&self) -> u32 {
        self.開始
    }

    pub fn 本数(&self) -> u32 {
        self.本数
    }
}

/// @contract 拘束の引数バイト列から数えた拘束の数。1以上であることを生成が保証する。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct 拘束の数(u32);

impl 拘束の数 {
    pub(super) fn 値(self) -> u32 {
        self.0
    }

    pub(super) fn 配列の長さ(self) -> usize {
        usize::try_from(self.0).unwrap_or_else(|_| panic!("拘束の数がusizeに収まらない"))
    }
}

pub(super) fn try_拘束の数を読む(拘束の引数バイト列: &[u8]) -> Result<拘束の数, 布の距離拘束の確認Error> {
    let バイト長 = 拘束の引数バイト列.len();
    if バイト長 == 0 || !バイト長.is_multiple_of(拘束1件のバイト数) {
        return Err(布の距離拘束の確認Error::拘束の引数バイト列が拘束の並びでない { バイト長 });
    }
    let 本数 = u32::try_from(バイト長 / 拘束1件のバイト数).unwrap_or_else(|_| panic!("拘束の数がu32に収まらない"));
    Ok(拘束の数(本数))
}

/// @explain 距離拘束の色の区間が先頭から隙間なく連続し、本数の合計が拘束の数と一致し、色の数が上限に収まることを確認する。
pub(super) fn check色の区間(区間list: &[布の彩色の区間], 本数: 拘束の数) -> Result<(), 布の彩色の確認Error> {
    check区間の連なり(区間list, 本数.値(), 布の彩色の色数上限)
}

/// @explain 区間が先頭から隙間なく連続し、本数の合計が拘束の本数と一致し、色の数が上限に収まることを確認する。距離拘束と曲げ拘束が上限を変えて読む。
pub(super) fn check区間の連なり(区間list: &[布の彩色の区間], 本数: u32, 色数上限: u32) -> Result<(), 布の彩色の確認Error> {
    let mut 期待する開始 = 0u32;
    for (番号, 区間) in 区間list.iter().enumerate() {
        if 区間.開始() != 期待する開始 {
            return Err(布の彩色の確認Error::色の区間が連続していない {
                番号, 開始: 区間.開始(), 期待する開始
            });
        }
        // @purpose 公開の入力であるため、本数の合計がu32を越える区間(リリース版では合計が巻き戻って被覆の検査を通る)を型付きで拒む。
        期待する開始 = 期待する開始.checked_add(区間.本数()).ok_or(布の彩色の確認Error::色の区間の本数の合計がu32を超えた { 番号 })?;
    }
    if 期待する開始 != 本数 {
        return Err(布の彩色の確認Error::色の区間が拘束を覆わない {
            合計: 期待する開始, 拘束の数: 本数
        });
    }
    if 区間list.len() > usize::try_from(色数上限).unwrap_or(usize::MAX) {
        return Err(布の彩色の確認Error::色の数が上限を超えた {
            色の数: 区間list.len(), 上限: 色数上限
        });
    }
    Ok(())
}
