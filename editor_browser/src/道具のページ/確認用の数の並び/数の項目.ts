import { ButtonC } from 'sengen-ui'
import { ボタンのクラス } from '../../シェル/道具のページの契約/index.ts'
import { 数の項目のクラス, 選択の状態 } from './style.css.ts'

// 数の項目とは、数の並びの1つの位置と値を示すボタンのことである。押すと、その位置を書き換える対象に選ぶ。
export class 数の項目 extends ButtonC {
    constructor() {
        super({ class: [ボタンのクラス, 数の項目のクラス] })
    }

    映す(位置: number, 値: number, 選ばれているか: boolean): this {
        this.setTextContent(`${位置}: ${値}`)
        return this.toggleAttribute(選択の状態.attribute, 選ばれているか, 選択の状態.value.選択中)
    }
}
