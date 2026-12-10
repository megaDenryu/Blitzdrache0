//! RIFFの塊: RIFF の本体に並ぶ、名前と長さを先に置いた1つの区切り。WAV では形式を書く `fmt ` と標本を書く `data` を読み、ほかは飛ばす。

/// RIFFの塊とは、RIFF の本体に並ぶ区切りのうちの1つであり、4バイトの名前と、長さが示すとおりの中身の組のことである。長さを示す4バイトと、奇数長の末尾に付く詰め物の1バイトは含まない。
#[derive(Debug, Clone, Copy)]
pub(super) struct RIFFの塊<'a> {
    名前: [u8; 4],
    中身: &'a [u8],
}

impl<'a> RIFFの塊<'a> {
    /// 名前と中身から作る。
    pub(super) fn new(名前: [u8; 4], 中身: &'a [u8]) -> Self {
        Self { 名前, 中身 }
    }

    /// 名前がこの4バイトと一致するか。
    pub(super) fn 名前が一致するか(&self, 名前: &[u8; 4]) -> bool {
        &self.名前 == 名前
    }

    /// 宣言された長さのとおりの中身。
    pub(super) fn 中身(&self) -> &'a [u8] {
        self.中身
    }
}
