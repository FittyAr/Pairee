# Dot-source it, then call Update-MSStoreToken before every `msstore` command.
#
# There is no client secret: GitHub signs a token that says which repository
# and environment the job runs in, and Microsoft Entra ID exchanges it for
# access to Partner Center (federated credential of the application). The
# token lasts a few minutes, less than an upload, and `msstore` reads
# MSSTORE_CLIENT_ASSERTION each time it starts, so each command gets a new one.
# The job needs `permissions: id-token: write`.
function Update-MSStoreToken {
    if (-not $env:ACTIONS_ID_TOKEN_REQUEST_URL) {
        throw 'No GitHub OIDC token: the job needs "permissions: id-token: write"'
    }
    $response = Invoke-RestMethod -MaximumRetryCount 3 -RetryIntervalSec 5 `
        -Uri "$env:ACTIONS_ID_TOKEN_REQUEST_URL&audience=api://AzureADTokenExchange" `
        -Headers @{ Authorization = "bearer $env:ACTIONS_ID_TOKEN_REQUEST_TOKEN" }
    Write-Host "::add-mask::$($response.value)"
    $env:MSSTORE_CLIENT_ASSERTION = $response.value
}
