import type { 位置3次元 } from '../../生成/編集資源契約.ts'
import type { 編集対象の道路一覧, 道路スプライン, 道路点の在り処 } from './編集モデル/index.ts'
import { find当たった道路点の在り処 } from './道路の当たり判定.ts'
import type {
    当たりの記録,
    道路点の選択状態,
    道路点編集の同期先,
    道路点編集の操作先,
    道路点編集対象ビュー,
} from './道路点編集の相手.ts'

// 道路点マーカーを左ボタンでつかみ、地表に沿って動かし、離した位置で確定する操作サービス。
// ドラッグの途中は編集モデルを直に書き換えて帯とマーカーを追従させ、コマンドとして積むのは
// 離したときの1回だけにする。取り消し1回でつかむ前の位置へ戻るようにするためである。
export class 道路点ドラッグハンドラ {
    private _つかんだ時の位置: 位置3次元 | null = null
    private _つかんでから動かしたか: boolean = false
    private _ドラッグ直後のクリックか: boolean = false

    public constructor(
        private readonly _道路一覧: 編集対象の道路一覧,
        private readonly _状態: 道路点の選択状態,
        private readonly _ビュー: 道路点編集対象ビュー,
        private readonly _操作: 道路点編集の操作先,
        private readonly _同期: 道路点編集の同期先,
    ) {}

    // 動かして離した直後には、ブラウザがクリックも続けて配る。そのクリックを選択や挿入として
    // 扱うと、動かした先で意図しない編集が起きるため、呼び出し元が1回だけ読み飛ばす。
    public get ドラッグ直後のクリックか(): boolean {
        return this._ドラッグ直後のクリックか
    }

    public クリックの読み飛ばしを終える(): void {
        this._ドラッグ直後のクリックか = false
    }

    // 道路点をつかめたらtrueを返す。呼び出し元はそのとき筆致もカメラ操作も走らせない。
    public onポインタ押下(ボタン: number, 当たり一覧: readonly 当たりの記録[]): boolean {
        if (ボタン !== 0) return false
        const 在り処 = find当たった道路点の在り処(当たり一覧, this._ビュー.道路点マーカー)
        const 点 = 在り処 === null ? null : this._道路一覧.calc道路点の位置(在り処)
        if (在り処 === null || 点 === null) return false

        this._つかんだ時の位置 = { ...点 }
        this._つかんでから動かしたか = false
        this._状態.つかんでいる道路点 = 在り処
        this._状態.選択中の道路点 = 在り処
        this._状態.アクティブな道路の添字 = 在り処.道路添字
        this._同期.道路を同期する()
        this._同期.UIを同期する()
        return true
    }

    // つかんでいる間はtrueを返し、呼び出し元にブラシ表示や筆致を飛ばさせる。
    public onポインタ移動(当たり一覧: readonly 当たりの記録[]): boolean {
        const 在り処 = this._状態.つかんでいる道路点
        if (在り処 === null) return false
        const 地形の当たり = 当たり一覧.find((当たり) => 当たり.部品.実体 === this._ビュー.地形.実体)
        if (地形の当たり !== undefined) {
            const 交差点 = 地形の当たり.交差点
            this._道路スプライン(在り処).点を移動する(在り処.制御点添字, { x: 交差点.x, y: 交差点.y, z: 交差点.z })
            this._つかんでから動かしたか = true
            this._同期.道路を同期する()
        }
        return true
    }

    public onポインタ解放(ボタン: number): void {
        const 在り処 = this._状態.つかんでいる道路点
        const つかんだ時の位置 = this._つかんだ時の位置
        if (ボタン !== 0 || 在り処 === null) return
        this._状態.つかんでいる道路点 = null
        this._つかんだ時の位置 = null

        const 離した位置 = this._道路一覧.calc道路点の位置(在り処)
        if (!this._つかんでから動かしたか || つかんだ時の位置 === null || 離した位置 === null) {
            this._同期.道路を同期する()
            return
        }
        this._ドラッグ直後のクリックか = true
        const 新しい位置 = { ...離した位置 }
        // 取り消しの断片がつかむ前の位置を覚えるよう、いったん元へ戻してからコマンドとして積み直す。
        this._道路スプライン(在り処).点を移動する(在り処.制御点添字, つかんだ時の位置)
        this._操作.コマンドを実行する({
            種類: '道路点を移動する',
            値: { 対象: this._道路一覧.道路対象を作る(在り処.道路添字), 添字: 在り処.制御点添字, 新しい位置 },
        })
    }

    private _道路スプライン(在り処: 道路点の在り処): 道路スプライン {
        return this._道路一覧.道路を取り出す(在り処.道路添字)
    }
}
