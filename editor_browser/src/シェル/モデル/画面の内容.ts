import type { ファイルタブ } from './ファイルタブ.ts'
import type { ファイルタブの表示 } from './ファイルタブの表示.ts'
import type { シェルの接続の状態 } from './シェルの接続の状態.ts'
import type { プロジェクトの中身の状態 } from './プロジェクトの中身の状態.ts'
import type { 取り直しの進み } from './取り直しの進み.ts'

// 画面の内容とは、モデルが画面へ映すために、ある時点の状態を写して渡す変わらない値のことである。画面の部品はこの値だけを読み、モデルを書き換えない。
export interface 画面の内容 {
    readonly プロジェクトの中身: プロジェクトの中身の状態
    readonly 取り直しの進み: 取り直しの進み
    readonly タブ: readonly ファイルタブの表示[]
    readonly 選んでいるタブ: ファイルタブ | null
    readonly 選んでいるタブの表示: ファイルタブの表示 | null
    readonly シェルの接続の状態: シェルの接続の状態
    readonly プロジェクトの名前: string | null
    readonly 知らせ: readonly string[]
}
