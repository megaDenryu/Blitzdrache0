import { SelectC } from 'sengen-ui'
import { 入力欄のクラス } from '../../../シェル/道具のページの契約/index.ts'
import type { 値オブジェクト素データ } from '../../../生成/仕様編集.ts'
import type { バリアントの位置 } from '../操作/バリアントの位置.ts'
import type { 仕様編集の操作係 } from '../操作/仕様編集の操作係.ts'
import { カラム型の選択肢を作る } from './カラム型の選択肢.ts'

// カラム型の選択欄とは、カラム1本の型を選ぶ選択欄のことである。選んだ時点で、型を変える操作を1つ渡す(文字の欄でないため、下書きは持たない)。
// 選択肢の並びが変わったときだけ選択肢を作り直す(開いている選択肢を、映し直しで壊さないため)。
// 渡した操作が適用されなかったときは、次の映し直しで、最後に映したファイルの型へ戻る。
export class カラム型の選択欄 extends SelectC {
    private 並びの今 = ''
    private 変更先: { readonly 位置: バリアントの位置; readonly カラム位置: number } | undefined

    constructor(操作: 仕様編集の操作係) {
        super({ class: 入力欄のクラス })
        this.onSelectChange(() => {
            if (this.変更先 !== undefined) 操作.定義.カラムの型を変える(this.変更先.位置, this.変更先.カラム位置, this.getValue())
        })
    }

    映す(位置: バリアントの位置, カラム位置: number, 型名: string, 値オブジェクト: readonly 値オブジェクト素データ[]): void {
        this.変更先 = { 位置, カラム位置 }
        const 選択肢 = カラム型の選択肢を作る(型名, 値オブジェクト)
        const 並び = JSON.stringify(選択肢)
        if (並び !== this.並びの今) {
            this.並びの今 = 並び
            this.setOptions(選択肢.map((項目) => ({ value: 項目.値, text: 項目.表示 })))
        }
        if (this.getValue() !== 型名) this.setValue(型名)
    }
}
