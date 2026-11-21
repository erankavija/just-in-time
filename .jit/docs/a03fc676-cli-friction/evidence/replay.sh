#!/bin/zsh
# Replays distinct failing forms from the friction audit against the installed jit, in a disposable copy of the store.
R=${1:?scratch dir}; rm -rf $R/repo; mkdir -p $R/repo; cd $R/repo; git init -q; cp -r /home/vkaskivuo/Projects/just-in-time/.jit .; rm -f .jit/server.pid.json
git add -A >/dev/null; git -c user.name=r -c user.email=r@example.invalid commit -qm snap
I=dfd0885c   # an issue with requirement items
while IFS= read -r c; do [[ -z $c ]] && continue; out=$(eval "$c" 2>&1); ec=$?; print -r -- "### [$ec] $c"; print -r -- "${out[1,300]}" | grep -v '^$' | head -3; done <<LIST
jit item show @/issue/$I
jit item show $I
jit item show @/issue/$I/REQ-01
jit item show REQ-01
jit item show invariant/single-source-prose
jit item show single-source-prose
jit item show $I:REQ-01
jit item show $I REQ-01
jit item show @/charter/D-18 @/charter/D-20
jit item list --issue $I
jit item show @/requirement/$I/REQ-01
jit item show @/issue/$I/requirement/REQ-09
jit gate status $I
jit gate status $I --all --findings
jit gate list $I
jit claim status $I
jit claim status --all
jit claim release $I --reason x
jit issue status
jit doc dir
jit doc dir $I active
jit gate pass $I
jit gate check
jit gate history
jit gate findings $I code-review
jit gate status-all $I
jit gate evaluate $I cargo-ci --dry-run
jit query all
jit lease --help
jit issue assign $I agent:w
jit issue release $I
jit issue comment $I
jit issue export
jit issue label
jit doc check-links $I
jit issue show $I --format json
jit graph deps $I --transitive
jit graph show $I
jit graph upstream $I
jit validate $I $I
jit worktree info --field data_root
jit issue create "Probe epic" --type epic
jit issue update $I --title "-leading hyphen"
jit dep add 0735879a f57396c9
LIST
print "### JSON shapes"
print -r -- "issue status 1 id: $(jit issue status $I --json | jq -c 'keys')"
print -r -- "issue status 2 ids: $(jit issue status $I e883614b --json | jq -c 'keys')"
print -r -- "issue show dependencies[0]: $(jit issue show 0735879a --json | jq -c '.dependencies[0]|keys')"
print -r -- "issue show gate key: $(jit issue show $I --json | jq -c 'keys|map(select(test("gate")))')  storage: $(jq -c 'keys|map(select(test("gate")))' .jit/issues/dfd0885c-*.json)"
print -r -- "gate status latest: $(jit gate status $I cargo-ci --json 2>&1 | jq -c 'keys' 2>&1)"
print -r -- "gate status --all: $(jit gate status $I --all --json | jq -c 'keys')"
