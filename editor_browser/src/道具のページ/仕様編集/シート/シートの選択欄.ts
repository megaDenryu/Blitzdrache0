import { SelectC } from 'sengen-ui'
import type { 仕様データの素データ } from '../../../生成/仕様編集.ts'
import type { 仕様編集の操作係 } from '../操作/仕様編集の操作係.ts'
import { シートの選択欄のクラス } from './style.css.ts'

// シートの選択欄とは、狭い画面で、ファイルのシートの名前から1枚を選ぶ選択欄のことである。選ぶと、そのシートを選んでいるシートにする。
// シートの識別子と名前の並びが変わったときだけ選択肢を作り直す(開いている選択肢と選んでいる値を、映し直しで壊さないため)。
export class シートの選択欄 extends SelectC {
    private 並びの今 = ''

    constructor(操作: 仕様編集の操作係) {
        super({ class: シートの選択欄のクラス })
        this.onSelectChange(() => 操作.シートを選ぶ(this.getValue()))
    }

    映す(ファイル: 仕様データの素データ, 選んでいる識別子: string | undefined): void {
        const 並び = JSON.stringify(ファイル.map((シート) => [シート.id, シート.name]))
        if (並び !== this.並びの今) {
            this.並びの今 = 並び
            this.setOptions(ファイル.map((シート) => ({ value: シート.id, text: シート.name })))
        }
        if (選んでいる識別子 !== undefined && this.getValue() !== 選んでいる識別子) this.setValue(選んでいる識別子)
    }
}
