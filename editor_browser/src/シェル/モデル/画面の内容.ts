import type { 道具のページの登録簿 } from '../登録簿/道具のページの登録簿.ts'
import type { ファイルタブ } from './ファイルタブ.ts'
import type { ファイルタブの表示 } from './ファイルタブの表示.ts'
import type { シェルの接続の状態 } from './シェルの接続の状態.ts'
import type { 保存先の一覧の状態 } from './保存先の一覧の状態.ts'

// 画面の内容とは、モデルが画面へ映すために、ある時点の状態を写して渡す変わらない値のことである。画面の部品はこの値だけを読み、モデルを書き換えない。
export interface 画面の内容 {
    readonly 保存先の一覧: 保存先の一覧の状態
    readonly 登録簿: 道具のページの登録簿
    readonly タブ: readonly ファイルタブの表示[]
    readonly 選んでいるタブ: ファイルタブ | null
    readonly 選んでいるタブの表示: ファイルタブの表示 | null
    readonly シェルの接続の状態: シェルの接続の状態
    readonly プロジェクトの名前: string | null
    readonly 知らせ: readonly string[]
}
