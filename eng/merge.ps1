[CmdletBinding()]
param(
    [Parameter(Mandatory)][int]$Number,
    [Parameter(Mandatory)][long]$Run
)
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
Set-Location "$PSScriptRoot/.."
$repo = 'hideyukiMORI/NeNeFlow'
$head = git rev-parse HEAD
$actor = gh api user | ConvertFrom-Json
$mail = "$($actor.id)+$($actor.login)@users.noreply.github.com"
if ((git config --local user.email) -ne $mail) { throw 'GIT-003: private email mismatch' }
$pr = gh pr view $Number -R $repo --json state,baseRefName,headRefOid,isDraft,mergeStateStatus,title | ConvertFrom-Json
$ci = gh run view $Run -R $repo --json headSha,conclusion,event,workflowName,jobs | ConvertFrom-Json
if ($pr.state -ne 'OPEN' -or $pr.baseRefName -ne 'main' -or $pr.isDraft -or
    $pr.mergeStateStatus -ne 'CLEAN' -or $pr.headRefOid -ne $head -or
    $ci.headSha -ne $head -or $ci.event -ne 'pull_request' -or $ci.workflowName -ne 'check' -or
    $ci.conclusion -ne 'success' -or @($ci.jobs | Where-Object { $_.name -eq 'check' -and $_.conclusion -eq 'success' }).Count -ne 1) {
    throw 'GIT-004: final HEAD check is not ready'
}
$body = ''
if ($pr.title -match '!: ') {
    $body = git log -1 --format=%B | Where-Object { $_ -match '^BREAKING CHANGE: .+' } | Select-Object -First 1
    if (!$body) { throw 'GIT-003: missing breaking change footer' }
}
gh pr merge $Number -R $repo --squash --match-head-commit $head --author-email $mail --subject $pr.title --body $body
$merged = gh pr view $Number -R $repo --json state,mergeCommit | ConvertFrom-Json
if ($merged.state -ne 'MERGED') { throw 'GIT-004: merge not confirmed' }
$commit = gh api "repos/$repo/commits/$($merged.mergeCommit.oid)" | ConvertFrom-Json
if ($commit.commit.author.email -ne $mail -or $commit.commit.committer.email -notin @($mail,'noreply@github.com')) {
    throw 'GIT-003: remote author metadata mismatch'
}
Write-Output "Verified squash $($commit.sha)"
