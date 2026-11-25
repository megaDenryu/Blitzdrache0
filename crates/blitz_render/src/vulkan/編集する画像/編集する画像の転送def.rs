//! 編集する画像1枚に対してそのフレームで実行する、区画のコピーの並びである。受け取るのは書き込み元のバッファと書き込み元へ写した区画と、登録済みの画像の情報、積むのは原寸の縮小段へのコピーとバリアと、下の縮小段の範囲の作り直しである。
//! 転送はフレームのグラフの先頭の転送のパス(`編集する画像の転送のパス`)が積む。画像の全部の縮小段が転送先の配置にある状態から積み始め、全部の縮小段を転送先の配置へ揃えて終える。
//!
//! 書き込み元の中の並びは、待ち行列が受けた順に詰めて置く。どの区画の長さも4の倍数(RGBA8の1画素が4バイト)であるため、各コピーの開始位置はVulkanが求める画素の大きさの倍数になる。
//! 画像ごとに1件へまとめるのは、グラフへ同じ画像を2度登録すると状態の追跡が2本並び、バリアを導けなくなるためである。
//! コピーは、画像1枚につき1回のコピー命令へ領域を並べて渡す。前に並べた区画と同じマスに触れる区画が来たときだけ、そこで命令を分け、前の書き込みを終えてから書くバリアを挟む。
//! 1つのコピー命令の中で書き込み先の領域が重なると、重なった画素にどちらが残るかが決まらないためである。呼び手は同じ位置を重ねて送らないので、普通は1回で済む。

use std::collections::BTreeSet;

use ash::vk;

use super::作り直しのマスdef::作り直しのマス;
use super::写す区画def::写した区画;
use super::区画の転送のバリア;
use super::登録済みの編集する画像def::登録済みの編集する画像;
use super::縮小段の中の矩形def::縮小段の中の矩形;
use super::縮小段の範囲の縮小コピー;
use crate::vulkan::gpu命令の積み先::GPU命令の積み先;
use crate::編集する画像def::{編集する画像の寸法, 編集する画像の識別子};

/// 書き込み元の中の開始位置から、原寸の縮小段の1つの矩形へ写すコピー1件。
#[derive(Debug, Clone, Copy)]
struct 区画のコピー {
    元の開始位置: vk::DeviceSize,
    矩形: 縮小段の中の矩形,
}

/// 編集する画像1枚へ、そのフレームに写す転送。
#[derive(Debug, Clone)]
pub(crate) struct 編集する画像の転送 {
    識別子: 編集する画像の識別子,
    元のバッファ: vk::Buffer,
    画像: vk::Image,
    ビュー: vk::ImageView,
    寸法: 編集する画像の寸法,
    コピーlist: Vec<区画のコピー>, // 受けた順
}

impl 編集する画像の転送 {
    /// 名指した画像へ、写した区画1つのコピーから始める転送。
    pub(super) fn from写した区画(区画: 写した区画, 元のバッファ: vk::Buffer, 登録: &登録済みの編集する画像) -> Self {
        Self {
            識別子: 区画.画像(),
            元のバッファ,
            画像: 登録.画像(),
            ビュー: 登録.ビュー(),
            寸法: 登録.寸法(),
            コピーlist: vec![区画のコピー::from写した区画(区画)],
        }
    }

    /// 同じ画像へ写した区画のコピーを、受けた順の後ろへ足す。前提: 区画はこの転送の画像を名指す。
    pub(super) fn コピーを足す(&mut self, 区画: 写した区画) {
        self.コピーlist.push(区画のコピー::from写した区画(区画));
    }

    pub(super) fn 識別子(&self) -> 編集する画像の識別子 {
        self.識別子
    }

    pub(super) fn 画像(&self) -> vk::Image {
        self.画像
    }

    pub(super) fn ビュー(&self) -> vk::ImageView {
        self.ビュー
    }

    /// この転送が書き込み元から写す画素の長さの和。
    pub(super) fn calc写すバイト数(&self) -> usize {
        self.コピーlist.iter().map(|コピー| コピー.矩形.calc画素のバイト数()).sum()
    }

    pub(super) fn 原寸の寸法(&self) -> vk::Extent2D {
        vk::Extent2D {
            width: self.寸法.幅(),
            height: self.寸法.高さ(),
        }
    }

    /// 区画を受けた順に原寸の縮小段へコピーし、下の縮小段を変わった範囲だけ作り直す。
    /// `画像`は、転送のパスがグラフへ宣言して解決した画像である。パスの中で触る画像を、グラフが状態を追う宣言済みの画像に限るため、持っている画像でなくこれを受ける。
    /// 前提: 画像の全部の縮小段は転送先の配置(TRANSFER_DST_OPTIMAL)にある。終えたときも全部の縮小段が転送先の配置にある。
    /// 前提: 元のバッファは、コピーの開始位置から区画の画素を書き終えており、このコマンドが終わるまで書き換えない。
    pub(super) fn 命令を積む(&self, 積み先: GPU命令の積み先<'_>, 画像: vk::Image) {
        self.原寸の縮小段へのコピーを積む(積み先, 画像);
        縮小段の範囲の縮小コピー::縮小段を範囲で作り直す(積み先, 画像, self.寸法, self.コピーlist.iter().map(|コピー| コピー.矩形));
    }

    // 前に並べた区画と同じマスに触れる区画の手前でだけコピー命令を分け、その間に前の書き込みを待つバリアを挟む。
    fn 原寸の縮小段へのコピーを積む(&self, 積み先: GPU命令の積み先<'_>, 画像: vk::Image) {
        let mut 領域list: Vec<vk::BufferImageCopy> = Vec::with_capacity(self.コピーlist.len());
        let mut 触れたマスset: BTreeSet<作り直しのマス> = BTreeSet::new();
        for コピー in &self.コピーlist {
            if コピー.矩形.iter原寸で触れるマス().any(|マス| 触れたマスset.contains(&マス)) {
                self.コピー命令を積む(積み先, 画像, &領域list);
                区画の転送のバリア::原寸の縮小段への書き込みを順に並べる(積み先, 画像);
                領域list.clear();
                触れたマスset.clear();
            }
            触れたマスset.extend(コピー.矩形.iter原寸で触れるマス());
            領域list.push(コピー.to_vulkanの領域());
        }
        self.コピー命令を積む(積み先, 画像, &領域list);
    }

    fn コピー命令を積む(&self, 積み先: GPU命令の積み先<'_>, 画像: vk::Image, 領域list: &[vk::BufferImageCopy]) {
        // 安全性: command_bufferは積み込み中で、画像の原寸の縮小段はTRANSFER_DST_OPTIMALにある(`命令を積む`の前提)。
        // 領域は画像の内側に収まり(受け取るときに確かめた)、同じ命令の領域どうしは同じマスに触れないので重ならない。元のバッファは各開始位置から領域の画素を書き終えている。
        unsafe {
            積み先.論理デバイス().cmd_copy_buffer_to_image(積み先.コマンドバッファ(), self.元のバッファ, 画像, vk::ImageLayout::TRANSFER_DST_OPTIMAL, 領域list);
        }
    }
}

impl 区画のコピー {
    fn from写した区画(区画: 写した区画) -> Self {
        Self {
            元の開始位置: vk::DeviceSize::try_from(区画.書き込み元の開始位置()).unwrap_or_else(|_| panic!("書き込み元の中の開始位置がu64に収まらない")),
            矩形: 縮小段の中の矩形::from区画の位置と寸法(区画.位置(), 区画.寸法()),
        }
    }

    fn to_vulkanの領域(self) -> vk::BufferImageCopy {
        vk::BufferImageCopy::default()
            .buffer_offset(self.元の開始位置)
            .image_subresource(vk::ImageSubresourceLayers::default().aspect_mask(vk::ImageAspectFlags::COLOR).mip_level(0).base_array_layer(0).layer_count(1))
            .image_offset(self.矩形.to_vulkanの左上の角())
            .image_extent(self.矩形.to_vulkanの寸法())
    }
}
