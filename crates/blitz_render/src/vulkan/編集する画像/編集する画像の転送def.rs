//! 編集する画像1枚へ、そのフレームに写す区画のコピーの並びと、写した後の縮小段の作り直し。受け取るのは書き込み元のバッファと転送待ちの区画の並び、積むのはコピーとblitとバリアである。
//! 転送はフレームのグラフの先頭の転送のパス(`編集する画像の転送のパス`)と、容量を超えたときの即時の転送(`即時の転送`)の2か所が積む。どちらも、画像の全部の段が転送先の配置にある状態から積み始め、全部の段を転送先の配置へ揃えて終える。
//!
//! 書き込み元の中の並びは、受けた順に詰めて置く。どの区画の長さも4の倍数(RGBA8の1画素が4バイト)であるため、各コピーの開始位置はVulkanが求める画素の大きさの倍数になる。
//! 画像ごとに1件へまとめるのは、グラフへ同じ画像を2度登録すると状態の追跡が2本並び、バリアを導けなくなるためである。同じ画像の中のコピーの順は受けた順のまま保つ。

use std::collections::BTreeMap;

use ash::vk;

use super::区画の転送のバリア;
use super::登録した編集する画像def::登録した編集する画像;
use super::縮小段の作り直しの範囲def::{calc段ごとの作り直し, 段の中の矩形, 段の作り直し};
use super::転送待ちの区画def::転送待ちの区画;
use crate::vulkan::gpu命令の積み先::GPU命令の積み先;
use crate::テクスチャ素材def::縮小段の寸法::calc縮小段の幅と高さ;
use crate::編集する画像def::{編集する画像の寸法, 編集する画像の識別子};

/// 書き込み元の中の開始位置から、原寸の段の1つの矩形へ写すコピー1件。
#[derive(Debug, Clone, Copy)]
struct 区画のコピー {
    元の開始位置: vk::DeviceSize,
    矩形: 段の中の矩形,
}

/// 編集する画像1枚へ、そのフレームに写す転送。
#[derive(Debug, Clone)]
pub(crate) struct 編集する画像の転送 {
    元のバッファ: vk::Buffer,
    画像: vk::Image,
    ビュー: vk::ImageView,
    寸法: 編集する画像の寸法,
    縮小段数: u32,
    コピーlist: Vec<区画のコピー>, // 受けた順
}

impl 編集する画像の転送 {
    /// 書き換えを受けた順に書き込み元へ詰めて置いたときの転送を、画像ごとに1件へまとめて並べる。
    /// 前提: どの書き換えも表に登録のある画像を名指し、その寸法の内側に収まる(受け取るときに確かめ、外した画像の書き換えは外すときに捨てた)。
    pub(super) fn 書き換えlistから組む(一覧: &[転送待ちの区画], 元のバッファ: vk::Buffer, 表: &BTreeMap<編集する画像の識別子, 登録した編集する画像>) -> Vec<Self> {
        let mut 開始位置: vk::DeviceSize = 0;
        let mut 画像ごと: Vec<(編集する画像の識別子, Self)> = Vec::new();
        for 書き換え in 一覧 {
            let コピー = 区画のコピー {
                元の開始位置: 開始位置,
                矩形: 段の中の矩形 {
                    左: 書き換え.位置().横(),
                    上: 書き換え.位置().縦(),
                    幅: 書き換え.寸法().幅(),
                    高さ: 書き換え.寸法().高さ(),
                },
            };
            match 画像ごと.iter_mut().find(|(画像, _)| *画像 == 書き換え.画像()) {
                Some((_, 転送)) => 転送.コピーlist.push(コピー),
                None => {
                    let Some(登録) = 表.get(&書き換え.画像()) else {
                        panic!("転送待ちの区画が登録の無い編集する画像{:?}を名指した(外すときに書き換えを捨てる規律が破れた)", 書き換え.画像());
                    };
                    画像ごと.push((書き換え.画像(), Self::from登録した画像(元のバッファ, 登録, コピー)));
                }
            }
            開始位置 += vk::DeviceSize::try_from(書き換え.バイト数()).unwrap_or_else(|_| panic!("区画の書き換えの長さがu64に収まらない"));
        }
        画像ごと.into_iter().map(|(_, 転送)| 転送).collect()
    }

    fn from登録した画像(元のバッファ: vk::Buffer, 登録: &登録した編集する画像, 最初のコピー: 区画のコピー) -> Self {
        Self {
            元のバッファ,
            画像: 登録.画像(),
            ビュー: 登録.ビュー(),
            寸法: 登録.寸法(),
            縮小段数: 登録.縮小段数(),
            コピーlist: vec![最初のコピー],
        }
    }

    pub(super) fn 画像(&self) -> vk::Image {
        self.画像
    }

    pub(super) fn ビュー(&self) -> vk::ImageView {
        self.ビュー
    }

    pub(super) fn 縮小段数(&self) -> u32 {
        self.縮小段数
    }

    pub(super) fn 原寸の寸法(&self) -> vk::Extent2D {
        vk::Extent2D {
            width: self.寸法.幅(),
            height: self.寸法.高さ(),
        }
    }

    /// 区画を受けた順にコピーし、縮小段を変わった範囲だけ作り直す。
    /// 前提: 画像の全部の段は転送先の配置(TRANSFER_DST_OPTIMAL)にある。終えたときも全部の段が転送先の配置にあり、書き込みは後に続く転送先の使い方より前に終わる。
    /// 前提: 元のバッファは、コピーの開始位置から区画の画素を書き終えており、このコマンドが終わるまで書き換えない。
    pub(super) fn 命令を積む(&self, 積み先: GPU命令の積み先<'_>, 画像: vk::Image) {
        for (添字, コピー) in self.コピーlist.iter().enumerate() {
            if self.コピーlist[..添字].iter().any(|前| 矩形が重なるか(前.矩形, コピー.矩形)) {
                区画の転送のバリア::同じ画像への書き込みを順に並べる(積み先, 画像, self.縮小段数);
            }
            self.コピーを積む(積み先, 画像, *コピー);
        }
        let 作り直し = calc段ごとの作り直し(self.寸法, self.縮小段数, self.コピーlist.iter().map(|コピー| コピー.矩形));
        for (段, 作り直し方) in (1..).zip(&作り直し) {
            区画の転送のバリア::段をblitの元へ切り替える(積み先, 画像, 段 - 1);
            self.段を作り直す(積み先, 画像, 段, 作り直し方);
        }
        let 元にした段の数 = u32::try_from(作り直し.len()).unwrap_or_else(|_| panic!("作り直した縮小段の数がu32に収まらない"));
        区画の転送のバリア::全部の段を転送先へ揃える(積み先, 画像, 元にした段の数, self.縮小段数);
    }

    fn コピーを積む(&self, 積み先: GPU命令の積み先<'_>, 画像: vk::Image, コピー: 区画のコピー) {
        let 領域 = vk::BufferImageCopy::default()
            .buffer_offset(コピー.元の開始位置)
            .image_subresource(vk::ImageSubresourceLayers::default().aspect_mask(vk::ImageAspectFlags::COLOR).mip_level(0).base_array_layer(0).layer_count(1))
            .image_offset(vk::Offset3D {
                x: to画像の中の座標(コピー.矩形.左),
                y: to画像の中の座標(コピー.矩形.上),
                z: 0,
            })
            .image_extent(vk::Extent3D {
                width: コピー.矩形.幅,
                height: コピー.矩形.高さ,
                depth: 1,
            });
        // 安全性: command_bufferは積み込み中で、画像の原寸の段はTRANSFER_DST_OPTIMALにある(`命令を積む`の前提)。
        // 矩形は画像の内側に収まり(受け取るときに確かめた)、元のバッファはこの開始位置から矩形の画素を書き終えている。
        unsafe {
            積み先.論理デバイス().cmd_copy_buffer_to_image(積み先.コマンドバッファ(), self.元のバッファ, 画像, vk::ImageLayout::TRANSFER_DST_OPTIMAL, &[領域]);
        }
    }

    // 1つ上の段から、作り直し方の範囲をblitで縮めて書く。一部の矩形は、上の段の2倍の矩形から2対1で縮める。
    fn 段を作り直す(&self, 積み先: GPU命令の積み先<'_>, 画像: vk::Image, 段: u32, 作り直し方: &段の作り直し) {
        let blitの並び: Vec<vk::ImageBlit> = match 作り直し方 {
            段の作り直し::全体 => {
                let (上の幅, 上の高さ) = calc縮小段の幅と高さ(self.寸法.幅(), self.寸法.高さ(), 段 - 1);
                let (幅, 高さ) = calc縮小段の幅と高さ(self.寸法.幅(), self.寸法.高さ(), 段);
                vec![blitを組む(段, [0, 0, 上の幅, 上の高さ], [0, 0, 幅, 高さ])]
            }
            段の作り直し::一部(矩形list) => 矩形list
                .iter()
                .map(|矩形| blitを組む(段, [矩形.左 * 2, 矩形.上 * 2, (矩形.左 + 矩形.幅) * 2, (矩形.上 + 矩形.高さ) * 2], [矩形.左, 矩形.上, 矩形.左 + 矩形.幅, 矩形.上 + 矩形.高さ]))
                .collect(),
        };
        // 安全性: command_bufferは積み込み中で、1つ上の段はこの直前のバリアでTRANSFER_SRC_OPTIMALへ、この段はTRANSFER_DST_OPTIMALにある。
        // 矩形はどれも段の内側に収まり、同じ段の矩形は重ならない(升の集合で重複を除いた)。
        unsafe {
            積み先.論理デバイス().cmd_blit_image(
                積み先.コマンドバッファ(),
                画像,
                vk::ImageLayout::TRANSFER_SRC_OPTIMAL,
                画像,
                vk::ImageLayout::TRANSFER_DST_OPTIMAL,
                &blitの並び,
                vk::Filter::LINEAR,
            );
        }
    }
}

/// 上の段の`[左, 上, 右, 下]`から、段の`[左, 上, 右, 下]`へ縮めるblit1件。右と下は含まない端である。
fn blitを組む(段: u32, 元: [u32; 4], 先: [u32; 4]) -> vk::ImageBlit {
    let 段の層 = |段番号: u32| vk::ImageSubresourceLayers::default().aspect_mask(vk::ImageAspectFlags::COLOR).mip_level(段番号).base_array_layer(0).layer_count(1);
    let 角 = |x: u32, y: u32| vk::Offset3D {
        x: to画像の中の座標(x),
        y: to画像の中の座標(y),
        z: 0,
    };
    let 奥の角 = |x: u32, y: u32| vk::Offset3D { z: 1, ..角(x, y) };
    vk::ImageBlit::default()
        .src_subresource(段の層(段 - 1))
        .src_offsets([角(元[0], 元[1]), 奥の角(元[2], 元[3])])
        .dst_subresource(段の層(段))
        .dst_offsets([角(先[0], 先[1]), 奥の角(先[2], 先[3])])
}

fn 矩形が重なるか(甲: 段の中の矩形, 乙: 段の中の矩形) -> bool {
    甲.左 < 乙.左 + 乙.幅 && 乙.左 < 甲.左 + 甲.幅 && 甲.上 < 乙.上 + 乙.高さ && 乙.上 < 甲.上 + 甲.高さ
}

// 画像の寸法はVulkanの2次元の画像の寸法の上限(実機で16384以下)に収まるため、その内側の位置は必ず`i32`に収まる。
fn to画像の中の座標(値: u32) -> i32 {
    i32::try_from(値).unwrap_or_else(|_| panic!("編集する画像の内側の位置{値}がi32に収まらない(画像の寸法の上限の前提が破れた)"))
}
