import { TBodyC } from 'sengen-ui'
import type { 仕様データの素データ, 仕様バリアント素データ } from '../../../生成/仕様編集.ts'
import type { バリアントの位置 } from '../操作/バリアントの位置.ts'
import type { 仕様編集の操作係 } from '../操作/仕様編集の操作係.ts'
import type { 仕様編集のページの状態 } from '../ページの状態/index.ts'
import type { セルの種類 } from './セルの種類.ts'
import { 表の行 } from './表の行.ts'

// 表示する行だけを持つ。保存順の位置で部品を再利用し、表示順が変わっても編集先を保つ。
export class 表の本体 extends TBodyC {
    private readonly 行List = new Map<number, 表の行>()
    private 種類List: readonly セルの種類[] = []

    constructor(
        private readonly 状態: 仕様編集のページの状態,
        private readonly 操作: 仕様編集の操作係,
    ) {
        super()
    }

    種類を合わせる(新しい種類List: readonly セルの種類[]): void {
        const 前の種類List = this.種類List
        this.種類List = 新しい種類List
        this.行List.forEach((行) => 行.種類を合わせる(前の種類List, 新しい種類List))
    }

    映す(位置: バリアントの位置, バリアント: 仕様バリアント素データ, ファイル: 仕様データの素データ, 表示する位置: readonly number[]): void {
        const 見せる位置 = new Set(表示する位置)
        for (const [行位置, 行] of this.行List) {
            if (見せる位置.has(行位置)) continue
            行.delete()
            this.行List.delete(行位置)
        }
        表示する位置.forEach((行位置, 表示位置) => {
            let 行 = this.行List.get(行位置)
            if (行 === undefined) {
                行 = new 表の行(this.状態, this.操作, 行位置, this.種類List)
                this.行List.set(行位置, 行)
                this.insertChildAt(表示位置, 行)
            } else {
                this.moveChildToIndex(行, 表示位置)
            }
            行.映す(位置, バリアント, ファイル)
        })
    }
}
