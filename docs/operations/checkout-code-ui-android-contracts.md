# Checkout-code UI/Android contract (super-admin governed)

This document defines the backend contract for checkout-code validation with invoice and accessibility metadata. UI and Android clients must call an authenticated application backend, which calls this endpoint on their behalf. The super-admin token also authorizes queue administration: never embed it in browser bundles or Android apps.

## Provisioning

Set `APP__SERVER__SUPER_ADMIN_TOKENS` (comma-separated) from a secret store. With no tokens configured, super-admin endpoints cannot be used.

## Endpoint (trusted backend only)

- **Method**: `POST`
- **Path**: `/v1/admin/checkout-codes/validate`
- **Required header**: `x-super-admin-token`
- **Content-Type**: `application/json`

## Request payload

```json
{
  "checkoutCode": "GOHAY-2027-Q1",
  "project": "gohay",
  "invoice": {
    "invoiceReference": "INV-2027-001",
    "invoiceTotalMinor": 1500,
    "currency": "USD",
    "locale": "en-US",
    "accessibilityLabel": "Invoice amount and code summary",
    "screenReaderHint": "Double tap to open invoice breakdown",
    "androidContentDescription": "Invoice summary card"
  },
  "metadataTags": ["android", "high-contrast"]
}
```

### Project values

- `gohay`
- `aicotoken`
- `ai_advisor`

## Response payload

```json
{
  "result": {
    "project": "gohay",
    "normalizedCheckoutCode": "GOHAY-2027-Q1",
    "formatValid": true,
    "governance": {
      "requiresSuperAdmin": true,
      "requiredHeader": "x-super-admin-token"
    },
    "thirdwebContext": {
      "rpcBaseUrl": "rpc.thirdweb.com",
      "bundlerBaseUrl": "bundler.thirdweb.com",
      "paymasterBaseUrl": "bundler.thirdweb.com",
      "authHeaders": ["x-secret-key"]
    },
    "invoice": {
      "invoiceReference": "INV-2027-001",
      "invoiceTotalMinor": 1500,
      "currency": "USD",
      "locale": "en-US",
      "accessibilityLabel": "Invoice amount and code summary",
      "screenReaderHint": "Double tap to open invoice breakdown",
      "androidContentDescription": "Invoice summary card"
    },
    "metadataTags": ["android", "high-contrast"]
  }
}
```

`formatValid` only means the code is 1-64 ASCII letters, digits, `-` or `_`. It does **not** verify that the code was issued or applies to the project.

## Accessibility expectations

- `invoice.accessibilityLabel` is required and should summarize invoice context for assistive tech.
- `invoice.screenReaderHint` is optional but recommended for VoiceOver/TalkBack flows.
- `invoice.androidContentDescription` is optional and should mirror Android content-description usage.

## Invoice optimization expectations

- `invoiceTotalMinor` must use minor units (for example cents).
- `currency` must be three ASCII letters (for example `USD`).
- `locale` should match UI formatting context (for example `en-US`).
