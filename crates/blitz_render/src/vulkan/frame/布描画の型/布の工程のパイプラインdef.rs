//! @explain 布のコンピュートの工程が束縛するパイプライン13本とレイアウトのハンドル。持ち主は布の資源の`布パイプライン群`であり、
//! フレームの命令を積む工程はこの値をコピーで受け取って、工程ごとのパイプラインを`布の工程`で選ぶ。

use ash::vk;

use crate::布シェーダーdef::{布の工程, 布の工程ごとの値};

/// @contract 全工程のパイプラインは同じレイアウト(統一ディスクリプタと拘束の区間のプッシュ定数)を共有する。
#[derive(Clone, Copy)]
pub(crate) struct 布の工程のパイプライン {
    レイアウト: vk::PipelineLayout,
    工程ごと: 布の工程ごとの値<vk::Pipeline>,
}

impl 布の工程のパイプライン {
    pub(crate) fn from生成済みのハンドル(レイアウト: vk::PipelineLayout, 工程ごと: 布の工程ごとの値<vk::Pipeline>) -> Self {
        Self { レイアウト, 工程ごと }
    }

    pub(crate) fn パイプライン(&self, 工程: 布の工程) -> vk::Pipeline {
        *self.工程ごと.工程の(工程)
    }

    pub(crate) fn レイアウト(&self) -> vk::PipelineLayout {
        self.レイアウト
    }
}
