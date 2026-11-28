// Counted nouns in prose.

/**
 * `n` and the noun, plural unless `n` is one: `counted(1, 'match', 'matches')`.
 * @param {number} n @param {string} one @param {string} [many]  Defaults to `one` + "s".
 */
export const counted = (n, one, many = `${one}s`) => `${n} ${n === 1 ? one : many}`;
