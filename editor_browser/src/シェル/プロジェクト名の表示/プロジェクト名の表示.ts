import { DivC, 表示切替 } from 'sengen-ui'
import { プロジェクト名の表示のクラス } from './style.css.ts'

// プロジェクト名の表示とは、このページのプロジェクトの名前を、画面の最上段に出す欄のことである。
// 複数のプロジェクトのエディターを開いているとき、利用者がどのプロジェクトのページかを見分けるために出す。「接続した」を受けるまでは名前が分からないため、出さない。
export class プロジェクト名の表示 extends DivC {
    constructor() {
        super({ class: プロジェクト名の表示のクラス })
        this.映す(null)
    }

    映す(名前: string | null): this {
        return this.setTextContent(名前 === null ? '' : `プロジェクト: ${名前}`).toggleAttribute(表示切替.attribute, 名前 === null, 表示切替.value.hidden)
    }
}
