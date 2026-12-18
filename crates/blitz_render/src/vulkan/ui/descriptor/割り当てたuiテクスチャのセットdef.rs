//! @explain @purpose UIテクスチャ1枚に割り当てたディスクリプタセットと、それを配ったプールの番号の組。
//! 番号を一緒に持つのは、解放するときに配ったプールへ返すためである。プールは足すだけで途中で外さないため、番号は資源を破棄するまで変わらない。

use ash::vk;

#[derive(Clone, Copy)]
pub(crate) struct 割り当てたUIテクスチャのセット {
    セット: vk::DescriptorSet,
    プールの番号: usize, // UIテクスチャのディスクリプタ資源のプールlistの中の位置
}

impl 割り当てたUIテクスチャのセット {
    pub(super) const fn new(セット: vk::DescriptorSet, プールの番号: usize) -> Self {
        Self { セット, プールの番号 }
    }

    /// @explain パイプラインへの束縛へ渡す境界。
    pub(crate) const fn セットのハンドル(&self) -> vk::DescriptorSet {
        self.セット
    }

    pub(super) const fn プールの番号(&self) -> usize {
        self.プールの番号
    }
}
