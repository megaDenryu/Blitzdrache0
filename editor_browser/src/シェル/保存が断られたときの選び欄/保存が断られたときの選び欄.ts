import { div, DivC, LV2HtmlComponentBase, 配線ポート, 表示切替, type I配線可能 } from 'sengen-ui'
import { 押せるボタン } from '../道具のページの契約/index.ts'
import type { ファイルタブの表示 } from '../モデル/ファイルタブの表示.ts'
import { 行のクラス, 見出しのクラス, 選び欄のクラス, 説明のクラス } from './style.css.ts'

export interface I保存が断られたときの選び欄配線 {
    on上書きする(): void
    on読み直す(): void
    on名前を付けて保存を開く(): void
    on閉じる(): void
}

// 断りの見出しとは、保存を断られたファイルの名前と、何が起きたかと、保存先へはまだ何も書き込んでいないことを知らせる1文のことである。
class 断りの見出し extends DivC {
    constructor() {
        super({ class: 見出しのクラス })
    }

    名前を置く(名前: string): this {
        return this.setTextContent(
            `「${名前}」を保存できなかった。ファイルを開いた後または前回保存した後に、保存先がエディターの外で書き換えられたか消された。保存先へはまだ何も書き込んでいない。次の3つから選ぶ`,
        )
    }
}

// 選択肢の行とは、選べるものの1つを、押すボタンと、押すと何が残り何が消えるかの説明で並べた1行のことである。
class 選択肢の行 extends DivC {
    constructor(ボタン: 押せるボタン, 説明: string) {
        super({ class: 行のクラス })
        this.childs([ボタン, div({ class: 説明のクラス, text: 説明 })])
    }
}

// 保存が断られたときの選び欄とは、保存が、保存先を外で書き換えられたために断られたファイルタブで、上書きする・読み直す・名前を付けて保存の3つのどれかを選ばせる欄のことである。選ぶ画面を閉じただけなら何も変わらず、もう一度保存すると同じ断りが出る。
// 3つの名前と順は、ネイティブ版エディターの確認の画面と同じにする。操作できるのは、シェルの接続の状態が「接続している」のときだけである(閉じるは、いつでも押せる)。
export class 保存が断られたときの選び欄 extends LV2HtmlComponentBase implements I配線可能<I保存が断られたときの選び欄配線> {
    protected _componentRoot: DivC
    private readonly _配線 = new 配線ポート<I保存が断られたときの選び欄配線>('保存が断られたときの選び欄')
    private readonly _見出し = new 断りの見出し()
    private readonly _上書き = new 押せるボタン('上書きする')
    private readonly _読み直し = new 押せるボタン('読み直す')
    private readonly _名前を付けて保存 = new 押せるボタン('名前を付けて保存')

    constructor() {
        super()
        this._componentRoot = (
            div({ class: 選び欄のクラス }).childs([
                this._見出し,
                new 選択肢の行(this._上書き.onClick(() => this._配線.先.on上書きする()), '画面の内容を保存先へ書く。保存先の今の内容は消える。'),
                new 選択肢の行(this._読み直し.onClick(() => this._配線.先.on読み直す()), '保存先の今の内容を読み込む。画面の保存していない変更と取り消しの履歴は消え、戻せない。'),
                new 選択肢の行(this._名前を付けて保存.onClick(() => this._配線.先.on名前を付けて保存を開く()), '画面の内容を別の名前で保存する。保存先の今の内容は残る。'),
                new 押せるボタン('閉じる').setTooltip('何も変えずに閉じる。もう一度保存すると、同じ断りが出る').onClick(() => this._配線.先.on閉じる())])
        )
        this.映す(null, false)
    }

    配線する(配線: I保存が断られたときの選び欄配線): this {
        this._配線.配線する(配線)
        return this
    }

    // 断られて選びを待つタブがあれば、その名前を入れて出し、無ければ隠す。
    映す(対象: ファイルタブの表示 | null, 操作できるか: boolean): void {
        if (対象 !== null) this._見出し.名前を置く(対象.名前)
        this._上書き.使えるかを設定する(操作できるか)
        this._読み直し.使えるかを設定する(操作できるか)
        this._名前を付けて保存.使えるかを設定する(操作できるか)
        this._componentRoot.toggleAttribute(表示切替.attribute, 対象 === null, 表示切替.value.hidden)
    }
}
