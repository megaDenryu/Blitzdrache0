import { ButtonC } from 'sengen-ui'
import { ボタンのクラス } from '../../../シェル/道具のページの契約/index.ts'
import type { 仕様シート素データ } from '../../../生成/仕様編集.ts'
import type { 仕様編集の操作係 } from '../操作/仕様編集の操作係.ts'
import { シートタブのクラス, タブの選択の印 } from './style.css.ts'

// シートタブとは、シート1枚の名前を見せ、押すとそのシートを選ぶボタンのことである。指で押せる高さを持つ。
export class シートタブ extends ButtonC {
    private 識別子: string | undefined
    private 名前の今 = ''

    constructor(操作: 仕様編集の操作係) {
        super({ class: [ボタンのクラス, シートタブのクラス] })
        this.onClick(() => {
            if (this.識別子 !== undefined) 操作.シートを選ぶ(this.識別子)
        })
    }

    映す(シート: 仕様シート素データ, 選ばれているか: boolean): void {
        this.識別子 = シート.id
        if (シート.name !== this.名前の今) {
            this.名前の今 = シート.name
            this.setTextContent(シート.name)
        }
        this.toggleAttribute(タブの選択の印.attribute, 選ばれているか, タブの選択の印.value.選択中)
    }
}
