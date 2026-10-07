//! 再コンパイルの出力のパスの宣言。OSの一時ディレクトリの中で、ホットリロードの再コンパイルがslangcにSPIR-Vを書き出させるファイルの名前の正本である。
//!
//! 画素段を組ごとに別の名前へ書くのは、同じ入口名(`fragmentMain`)の4本が同じ名前へ上書きし合わないためである。
//! ルートのOSの一時ディレクトリは、シェーダーの監視を構築する1回だけ問い合わせる。

blitz_file::パスの木! {
    /// OSの一時ディレクトリの中の、ホットリロードの再コンパイルの置き場。
    pub(in crate::hot_reload) 一時ディレクトリの中の再コンパイルのパス {
        /// 再コンパイルの出力を置くディレクトリ。
        再コンパイルの出力: ディレクトリ(再コンパイルの出力のパス) = "blitzdrache0_hot_reload" {
            /// 共有頂点段のSPIR-V。
            共有頂点段: ファイル = "vertex.spv",
            /// 定数近似の標準金属粗さPBRの画素段のSPIR-V。
            定数近似の標準金属粗さpbrの画素段: ファイル = "fragment.spv",
            /// 定数近似の地表の層の重ね合わせの画素段のSPIR-V。
            定数近似の地表の層の画素段: ファイル = "scene_surface_layer_fragment.spv",
            /// 遠方環境の標準金属粗さPBRの画素段のSPIR-V。
            遠方環境の標準金属粗さpbrの画素段: ファイル = "scene_distant_environment_fragment.spv",
            /// 遠方環境の地表の層の重ね合わせの画素段のSPIR-V。
            遠方環境の地表の層の画素段: ファイル = "scene_surface_layer_distant_environment_fragment.spv",
        },
    }
}
