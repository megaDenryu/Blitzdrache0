//! @explain 台詞の識別子の畳み込み: 人物の識別子・話者・文から、台詞の識別子の64ビットの値を導く。

use blitz_rpg_conversation::台詞の識別子;

// @external @explain FNV-1a(64ビット)の開始値と掛ける値。
const 開始値: u64 = 0xcbf2_9ce4_8422_2325;
const 掛ける値: u64 = 0x0000_0100_0000_01b3;

/// @proof @purpose @contract @coupled 台詞の識別子の畳み込みとは、文字列を1つずつ足して、64ビットの値へ畳む途中の状態のことである。文字列は、UTF-8 のバイト数(符号なし64ビット・小さい桁が先の8バイト)と、続けて UTF-8 のバイト列として足す。長さを前に置くのは、区切りの違う組を同じ値にしないためである。
/// この導き方は、音声のファイルを台詞へ結ぶときに使う外へ出る約束であり、変えると全部の台詞の識別子が変わる。
pub(crate) struct 台詞の識別子の畳み込み {
    値: u64,
}

impl 台詞の識別子の畳み込み {
    pub(crate) fn new() -> Self {
        Self { 値: 開始値 }
    }

    // @explain 文字列の長さと中身を、この順に畳む。
    pub(crate) fn 文字列を足す(mut self, 文字列: &str) -> Self {
        let バイト列 = 文字列.as_bytes();
        // @external usize が64ビットより広い環境は無いので、飽和は起きない。
        let 長さ = u64::try_from(バイト列.len()).unwrap_or(u64::MAX);
        for バイト in 長さ.to_le_bytes().into_iter().chain(バイト列.iter().copied()) {
            self.値 = (self.値 ^ u64::from(バイト)).wrapping_mul(掛ける値);
        }
        self
    }

    pub(crate) fn to台詞の識別子(&self) -> 台詞の識別子 {
        台詞の識別子::from導いた値(self.値)
    }
}
