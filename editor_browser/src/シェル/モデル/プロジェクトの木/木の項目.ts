import type { エクスプローラーのファイルの項目, プロジェクトフォルダーからの相対パスの表記 } from '../../../生成/Webの契約.ts'

// 木のファイルとは、木の中のファイル1つのことである。名前は、位置の最後の部分である。
export interface 木のファイル {
    readonly 位置: プロジェクトフォルダーからの相対パスの表記
    readonly 名前: string
    readonly 項目: エクスプローラーのファイルの項目
}

// 木のフォルダーの中身とは、フォルダー(プロジェクトの直下を含む)のすぐ下にある、フォルダーとファイルの、名前の順の並びのことである。
export interface 木のフォルダーの中身 {
    readonly フォルダーList: readonly 木のフォルダー[]
    readonly ファイルList: readonly 木のファイル[]
}

// 木のフォルダーとは、プロジェクトの直下でないフォルダー1つのことである。
export interface 木のフォルダー extends 木のフォルダーの中身 {
    readonly 位置: プロジェクトフォルダーからの相対パスの表記
    readonly 名前: string
}
