import type { 木の位置 } from './木の位置.ts'

// 位置Setとは、木の位置を重なりなく集めたもののことである。位置の契約の表記を鍵の文字列にする所を、位置Mapと同じく、ここ1か所に閉じる。
export class 位置Set {
    private readonly 集まり = new Set<string>()

    足す(位置: 木の位置): void {
        this.集まり.add(位置.to契約の表記())
    }

    外す(位置: 木の位置): void {
        this.集まり.delete(位置.to契約の表記())
    }

    持つか(位置: 木の位置): boolean {
        return this.集まり.has(位置.to契約の表記())
    }
}
