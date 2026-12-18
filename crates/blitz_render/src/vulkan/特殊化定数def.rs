//! @explain @purpose @rejected @coupled @contract @external @see 特殊化定数とは、パイプラインを作るときに、シェーダーが `[vk::constant_id(N)]` で宣言した定数へ値を与えるものである。同じ SPIR-V から、分岐を畳み込んだ変種のパイプラインを作るために使う。
//!
//! 番号を値と別の型にするのは、番号をシェーダーの宣言と照合する1か所の定数(`特殊化定数の番号`の `const`)として宣言し、値はパイプラインを作るたびに変種ごとに与えるためである。
//! 番号と値を裸の `u32` の組で受けると、取り違えても型が通る。
//! 注意: シェーダーの宣言と番号の照合(テストか `cargo xtask conform` の照合の表)は、番号の定数を宣言する側が足す。
//! 参照: Vulkan 仕様書「Specialization Constants」(VkSpecializationInfo の constantID は1つの列の中で重ならないことを求める)

use ash::vk;

/// @explain シェーダーが `[vk::constant_id(N)]` で宣言した定数の番号 N。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct 特殊化定数の番号(u32);

impl 特殊化定数の番号 {
    pub(crate) const fn new(番号: u32) -> Self {
        Self(番号)
    }
}

/// @explain @purpose @external @contract 1本のパイプラインへ与える特殊化定数の並び。値は4バイトの整数で運ぶ。SPIR-V の真偽の特殊化定数も4バイト(VkBool32)で受けるためである。
/// 空の列は、特殊化定数を与えない今の作り方と同じパイプラインを作る。
#[derive(Debug, Clone, Default)]
pub(crate) struct 特殊化定数List {
    値の位置の並び: Vec<vk::SpecializationMapEntry>,
    バイト列: Vec<u8>,
}

impl 特殊化定数List {
    /// @explain @contract @external 番号`番号`の定数へ`値`を与えた列を返す。同じ番号を2度与えるのは呼び出し側の誤りであり、Vulkan の契約にも反する。
    pub(crate) fn with整数(mut self, 番号: 特殊化定数の番号, 値: u32) -> Self {
        assert!(!self.値の位置の並び.iter().any(|対応| 対応.constant_id == 番号.0), "特殊化定数の番号{}へ値を2度与えた", 番号.0);
        let 位置 = u32::try_from(self.バイト列.len()).unwrap_or_else(|_| panic!("特殊化定数のバイト列がu32に収まらない"));
        let バイト = 値.to_ne_bytes();
        self.値の位置の並び.push(vk::SpecializationMapEntry::default().constant_id(番号.0).offset(位置).size(バイト.len()));
        self.バイト列.extend_from_slice(&バイト);
        self
    }

    /// @explain @contract GPU境界: パイプラインのシェーダーの段へ渡す特殊化の情報。列が空なら`None`を返し、段へ特殊化の情報を与えない。
    pub(crate) fn to_vulkanの特殊化情報(&self) -> Option<vk::SpecializationInfo<'_>> {
        if self.値の位置の並び.is_empty() {
            return None;
        }
        Some(vk::SpecializationInfo::default().map_entries(&self.値の位置の並び).data(&self.バイト列))
    }
}
