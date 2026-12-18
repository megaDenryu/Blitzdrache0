//! @explain @purpose 見本と小物と部品のパスの宣言: 世界をまたいで読む原型のソースが並ぶ3つのディレクトリ。
//!
//! 3つを1つのファイルに置くのは、どれも宣言の表が原型として参照するglTFのファイルだけを持ち、世界のソースディレクトリと違って目録を持たないためである。

use blitz_engine::地表層テクスチャ集::エンジン材質名;

use crate::ソースアセットのパスdef::部品の名前;

blitz_file::パスの木! {
    /// @external 外から取得する標準サンプル。`fetch-assets` で取得するまで存在しない。
    pub 見本のパス {
        キツネ: ディレクトリ(キツネの見本のパス) = "Fox" {
            gltfのファイル: ファイル = "Fox.glb",
        },
        /// @explain 傷んだヘルメットの見本。
        ヘルメット: ディレクトリ(ヘルメットの見本のパス) = "DamagedHelmet" {
            gltfのファイル: ファイル = "DamagedHelmet.glb",
        },
    }
}

blitz_file::パスの木! {
    /// @external Blenderが書き出した小物。
    pub 小物のパス {
        /// @explain 柵の一区画。
        柵: ファイル = "fence_section.glb",
        樽: ファイル = "barrel.glb",
        木箱: ファイル = "wooden_crate.glb",
        /// @explain 材質を3つ持つ金具付きの木箱。
        金具付き木箱: ファイル = "banded_chest.glb",
        岩: ファイル = "boulder.glb",
        切り株: ファイル = "tree_stump.glb",
        小石: ファイル = "rock.glb",
        針葉樹: ファイル = "conifer.glb",
        石積みの小屋: ファイル = "stone_hut.glb",
        石垣: ファイル = "stone_wall.glb",
        杭: ファイル = "wooden_stake.glb",
        壺: ファイル = "clay_pot.glb",
        薪の山: ファイル = "firewood_pile.glb",
    }
}

blitz_file::パスの木! {
    /// @explain 組み立てに使う部品。部品IDはglTFのファイル名から決まる。
    pub 部品のパス {
        /// @explain 部品1つのglTFファイル。鍵は部品の名前である。
        gltfのファイル(部品の名前): ファイルの雛形 = "{}.glb",
    }
}

blitz_file::パスの木! {
    pub 地表層のタイルのパス {
        /// @explain 材質1つのタイル画像。鍵はエンジン材質名である。
        タイル画像(エンジン材質名): ファイルの雛形 = "{}.png",
    }
}
