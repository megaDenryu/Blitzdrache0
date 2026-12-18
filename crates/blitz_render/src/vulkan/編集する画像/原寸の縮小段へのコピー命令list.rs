//! @explain @contract @purpose 編集する画像1枚の原寸の縮小段へ、そのフレームに写す区画のコピーを、コピー命令ごとに区切って並べたもの。転送を組むときに並べ、転送のパスが積むときに区切りのとおりに読む。
//! 前に並べた区画と同じマスに触れる区画が来たときだけ、そこで命令を区切る。区切りの間には、転送が前の書き込みを待つバリアを挟む。
//! 1つのコピー命令の中で書き込み先の領域が重なると、重なった画素にどちらが残るかが決まらないためである。呼び手は同じ位置を重ねて送らないので、普通は1つの命令で済む。
//! 列と、最後の命令が触れたマスの集合は、フレームをまたいで確保を使い回す。区画を写すフレームごとに確保し直さないためである。

use std::collections::HashSet;

use ash::vk;

use super::作り直しのマスdef::作り直しのマス;
use super::縮小段の中の矩形def::縮小段の中の矩形;

#[derive(Default)]
pub(super) struct 原寸の縮小段へのコピー命令List {
    領域list: Vec<vk::BufferImageCopy>,                 // 受けた順。全部の命令の領域を続けて並べる
    命令の区切りlist: Vec<usize>,                       // 領域listの中で新しいコピー命令を始める位置。最初の命令の始まり(0)は持たない
    最後の命令が触れたマスset: HashSet<作り直しのマス>, // 次の区画で命令を区切るかを決めるために読む
    写すバイト数: usize,                                // 全部の領域の画素の長さの和
}

impl 原寸の縮小段へのコピー命令List {
    /// @explain 列を空にする。確保は残す。
    pub(super) fn 空にする(&mut self) {
        self.領域list.clear();
        self.命令の区切りlist.clear();
        self.最後の命令が触れたマスset.clear();
        self.写すバイト数 = 0;
    }

    /// @explain 書き込み元の`元の開始位置`から原寸の縮小段の`矩形`へ写すコピーを、受けた順の後ろへ足す。前に並べた区画と同じマスに触れるなら、ここで命令を区切る。
    pub(super) fn コピーを足す(&mut self, 元の開始位置: usize, 矩形: 縮小段の中の矩形) {
        if 矩形.iter原寸で触れるマス().any(|マス| self.最後の命令が触れたマスset.contains(&マス)) {
            self.命令の区切りlist.push(self.領域list.len());
            self.最後の命令が触れたマスset.clear();
        }
        self.最後の命令が触れたマスset.extend(矩形.iter原寸で触れるマス());
        self.領域list.push(to_vulkanの領域(元の開始位置, 矩形));
        self.写すバイト数 += 矩形.calc画素のバイト数();
    }

    /// @explain @contract コピー命令ごとの領域の列を、積む順に返す。2つ目から後の命令の前には、前の書き込みを待つバリアを挟む。
    pub(super) fn iterコピー命令(&self) -> impl Iterator<Item = &[vk::BufferImageCopy]> {
        let 始まりlist = std::iter::once(0).chain(self.命令の区切りlist.iter().copied());
        let 終わりlist = self.命令の区切りlist.iter().copied().chain(std::iter::once(self.領域list.len()));
        始まりlist.zip(終わりlist).map(|(始まり, 終わり)| &self.領域list[始まり..終わり])
    }

    pub(super) fn 写すバイト数(&self) -> usize {
        self.写すバイト数
    }
}

// @explain 書き込み元の中の開始位置から、原寸の縮小段の矩形へ写すコピー1件のVulkanの領域。
fn to_vulkanの領域(元の開始位置: usize, 矩形: 縮小段の中の矩形) -> vk::BufferImageCopy {
    vk::BufferImageCopy::default()
        .buffer_offset(vk::DeviceSize::try_from(元の開始位置).unwrap_or_else(|_| panic!("書き込み元の中の開始位置がu64に収まらない")))
        .image_subresource(vk::ImageSubresourceLayers::default().aspect_mask(vk::ImageAspectFlags::COLOR).mip_level(0).base_array_layer(0).layer_count(1))
        .image_offset(矩形.to_vulkanの左上の角())
        .image_extent(矩形.to_vulkanの寸法())
}
