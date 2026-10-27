// 文の中の位置の換算。コマンドの位置は Unicode のスカラー値の数であり、入力欄の位置は UTF-16 の符号単位の数である。
// 換算はブラウザが行う(エディターのコマンドはスカラー値の数だけを受ける)。

export function スカラー値の数(文: string): number {
    return Array.from(文).length
}

// 入力欄の位置を、文の先頭からのスカラー値の数へ換算する。位置が代理対の途中を指すときは、その字を数えに入れる。
export function 入力欄の位置をスカラー値の数へ換算する(文: string, 入力欄の位置: number): number {
    return スカラー値の数(文.slice(0, 入力欄の位置))
}

// 文の先頭からのスカラー値の数を、入力欄の位置へ換算する。数が文の長さを超えるときは、文の末尾の位置を返す。
export function スカラー値の数を入力欄の位置へ換算する(文: string, 数: number): number {
    return Array.from(文).slice(0, 数).join('').length
}
