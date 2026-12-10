import { DivC, SpanC } from 'sengen-ui'
import { 押せるボタン } from '../../../シェル/道具のページの契約/index.ts'
import type { 人物定義のページの状態 } from '../ページの状態/index.ts'
import { 知らせの表示の属性, 知らせ欄のクラス } from './style.css.ts'

// 操作を送らなかった知らせ欄とは、位置で指す操作を、位置がずれたために送らなかったとき、その旨と閉じるボタンを上端に出す欄のことである。
// 位置がずれたとは、画面が変わったため、押したときの番号が別の対象を指すかもしれないことである。知らせは、閉じるか、次の操作が適用されるまで出す。
// 取り消しの結果や、相手が先に変えたことなど、シェルが知らせる断りは、重ねて出さない。
export class 操作を送らなかった知らせ欄 extends DivC {
    private readonly 文言 = new SpanC()

    constructor(private readonly 状態: 人物定義のページの状態) {
        super({ class: 知らせ欄のクラス })
        this.childs([this.文言, new 押せるボタン('閉じる').onClick(() => 状態.送らなかった操作の知らせ.消す())])
    }

    映す(): void {
        const 文 = this.状態.送らなかった操作の知らせ.文()
        this.文言.setTextContent(文 ?? '')
        this.toggleAttribute(知らせの表示の属性.attribute, 文 !== undefined, 知らせの表示の属性.value.表示)
    }
}
