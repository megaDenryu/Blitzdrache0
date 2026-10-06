//! 毎描画の見え方の基準値。地形の世界・大規模世界・空の無い世界の順に、`描画の手順の列`の8回の描画機会ぶんの行を並べ、
//! 1行は描画視点一覧と`フレームの見え方の描画入力`の6つの欄を合わせた7つの欄の指紋である。
//!
//! 注意: この表は、見え方の描画入力の組み立てを作り直す前のコードで試験を走らせて書き出された表をそのまま貼ったものであり、作り直しの前後で値を比べる基準であるため、貼った後は、親のモジュールの注意が定める条件のときだけ取り直す。

use super::ゲームの起動の組み立ての定義::欄の数;

#[rustfmt::skip]
pub(super) const 基準値: [[u64; 欄の数]; 24] = [
    [0xf721bc090ad5d13e, 0x5f997278b08c7f2e, 0xee431b7c349b3949, 0x91d9d812da6d4915, 0x93b9e84018effe13, 0x4b72477f9c5c2f98, 0x42c7eae7ae09ac68], // 地形の世界の描画0
    [0xa41ac129d9769cad, 0x162b93cd3c0383a4, 0x8182e64d6e8dc078, 0x9f01416e94b07b06, 0xf521bf3e9d602953, 0x4b72477f9c5c2f98, 0x42c7eae7ae09ac68], // 地形の世界の描画1
    [0xf234c4c999ca3681, 0x162b93cd3c0383a4, 0x8182e64d6e8dc078, 0xb6ed8737092a50ea, 0xf521bf3e9d602953, 0x4b72477f9c5c2f98, 0x42c7eae7ae09ac68], // 地形の世界の描画2
    [0xb3898177921ccb38, 0xf0e0f40368ac7863, 0x1da87197c7cc1690, 0x7b23f5bc7b182dc3, 0x754698084dbb7dab, 0x4b72477f9c5c2f98, 0x42c7eae7ae09ac68], // 地形の世界の描画3
    [0xd0cd83c2ed8c815c, 0xa6fee393e3c0079f, 0xf04ff9b549f200f9, 0x0eec3bda6c6e40ad, 0x0c50ec06afe9d476, 0x4b72477f9c5c2f98, 0x42c7eae7ae09ac68], // 地形の世界の描画4
    [0xfdb69eb425b0d2a4, 0xab64d5074eb6df05, 0xb687ef4c7cf2e4fd, 0x3a82603f749f9733, 0x2be0eb5d129e00c6, 0x4b72477f9c5c2f98, 0x42c7eae7ae09ac68], // 地形の世界の描画5
    [0xaa49df7ba9b04720, 0xa0501216a9bdc7b0, 0x0e805beb866b24eb, 0xde0e7fe38f22c666, 0xa86b42063fae775b, 0x4b72477f9c5c2f98, 0x42c7eae7ae09ac68], // 地形の世界の描画6
    [0x36d1e80e3999e04f, 0xc47a073f1c6317ea, 0x32cc941157feb515, 0xbc9252f72309df2f, 0xe870eeb863f60275, 0x4b72477f9c5c2f98, 0x42c7eae7ae09ac68], // 地形の世界の描画7
    [0x789b051053787768, 0xba245f6659ff7783, 0xee431b7c349b3949, 0xc234505d4c125d9f, 0x93b9e84018effe13, 0x4b72477f9c5c2f98, 0x42c7eae7ae09ac68], // 大規模世界の描画0
    [0xe581072df7617f84, 0x09c9a6a8cba03599, 0x8182e64d6e8dc078, 0x54b3981c112823fc, 0xf521bf3e9d602953, 0x4b72477f9c5c2f98, 0x42c7eae7ae09ac68], // 大規模世界の描画1
    [0xe4bcd3b667cc1cc4, 0x09c9a6a8cba03599, 0x8182e64d6e8dc078, 0xbcf29a6a3f428b70, 0xf521bf3e9d602953, 0x4b72477f9c5c2f98, 0x42c7eae7ae09ac68], // 大規模世界の描画2
    [0xe4bcd3b667cc1cc4, 0x4e9cdc6b66515c98, 0x1da87197c7cc1690, 0x5b3c9d60fcbcc941, 0x754698084dbb7dab, 0x4b72477f9c5c2f98, 0x42c7eae7ae09ac68], // 大規模世界の描画3
    [0x0c46bce9908db256, 0xa7ec54ddd5a9020c, 0xf04ff9b549f200f9, 0x83b6d5be494e482c, 0x0c50ec06afe9d476, 0x4b72477f9c5c2f98, 0x42c7eae7ae09ac68], // 大規模世界の描画4
    [0xeab85dcffec79755, 0x81dc7721124bb422, 0xb687ef4c7cf2e4fd, 0x9b536dcf6dd78aea, 0x2be0eb5d129e00c6, 0x4b72477f9c5c2f98, 0x42c7eae7ae09ac68], // 大規模世界の描画5
    [0xeab85dcffec79755, 0xb5a4c28953b53f3d, 0x0e805beb866b24eb, 0xb029fce2d6f350b1, 0xa86b42063fae775b, 0x4b72477f9c5c2f98, 0x42c7eae7ae09ac68], // 大規模世界の描画6
    [0xeab85dcffec79755, 0x96d96163a21f5597, 0x32cc941157feb515, 0xaaaf99296c45a2c6, 0xe870eeb863f60275, 0x4b72477f9c5c2f98, 0x42c7eae7ae09ac68], // 大規模世界の描画7
    [0x0b427341c62998bb, 0xc7aa5397f861ca85, 0x669b18c6d2d9c95b, 0x669b18c6d2d9c95b, 0x669b18c6d2d9c95b, 0x4b72477f9c5c2f98, 0x42c7eae7ae09ac68], // 空の無い世界の描画0
    [0xfdb68a3be8a153c6, 0xc7aa5397f861ca85, 0x669b18c6d2d9c95b, 0x669b18c6d2d9c95b, 0x669b18c6d2d9c95b, 0x4b72477f9c5c2f98, 0x42c7eae7ae09ac68], // 空の無い世界の描画1
    [0x0dfcb1e6c875bc0d, 0xc7aa5397f861ca85, 0x669b18c6d2d9c95b, 0x669b18c6d2d9c95b, 0x669b18c6d2d9c95b, 0x4b72477f9c5c2f98, 0x42c7eae7ae09ac68], // 空の無い世界の描画2
    [0x0dfcb1e6c875bc0d, 0xc7aa5397f861ca85, 0x669b18c6d2d9c95b, 0x669b18c6d2d9c95b, 0x669b18c6d2d9c95b, 0x4b72477f9c5c2f98, 0x42c7eae7ae09ac68], // 空の無い世界の描画3
    [0x71ab7bfd4e955bce, 0xc7aa5397f861ca85, 0x669b18c6d2d9c95b, 0x669b18c6d2d9c95b, 0x669b18c6d2d9c95b, 0x4b72477f9c5c2f98, 0x42c7eae7ae09ac68], // 空の無い世界の描画4
    [0x22dd03bfeefcaf5e, 0xc7aa5397f861ca85, 0x669b18c6d2d9c95b, 0x669b18c6d2d9c95b, 0x669b18c6d2d9c95b, 0x4b72477f9c5c2f98, 0x42c7eae7ae09ac68], // 空の無い世界の描画5
    [0x22dd03bfeefcaf5e, 0xc7aa5397f861ca85, 0x669b18c6d2d9c95b, 0x669b18c6d2d9c95b, 0x669b18c6d2d9c95b, 0x4b72477f9c5c2f98, 0x42c7eae7ae09ac68], // 空の無い世界の描画6
    [0x22dd03bfeefcaf5e, 0xc7aa5397f861ca85, 0x669b18c6d2d9c95b, 0x669b18c6d2d9c95b, 0x669b18c6d2d9c95b, 0x4b72477f9c5c2f98, 0x42c7eae7ae09ac68], // 空の無い世界の描画7
];
