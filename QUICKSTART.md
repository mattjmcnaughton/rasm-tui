# Quick Start Guide

## Prerequisites

1. **Rust toolchain**: Install via [rustup](https://rustup.rs/)
2. **AWS credentials**: Configure via AWS CLI or environment variables

## Setup AWS Credentials

Option 1: Environment variables
```bash
export AWS_ACCESS_KEY_ID=your_access_key
export AWS_SECRET_ACCESS_KEY=your_secret_key
export AWS_REGION=us-east-1
```

Option 2: AWS CLI
```bash
aws configure
```

## Build and Run

```bash
# Build
cargo build

# Run
cargo run
```

## Testing the Application

### 1. Basic Navigation

Once the app starts, you should see a tree view of your secrets.

- Press `j` to move down
- Press `k` to move up
- Press `l` or `Enter` on a folder to expand it
- Press `h` to collapse a folder

### 2. View a Secret

- Navigate to a secret (not a folder)
- Press `l` or `Enter` to view details
- Press `Space` to reveal the secret value
- Press `q` or `Esc` to go back

### 3. Create a Secret

- Press `o` to open the create dialog
- Enter the secret name (e.g., `test/my-secret`)
- Enter the secret value
- Press `Enter` to save

### 4. Edit a Secret

- Navigate to a secret and view it
- Press `e` to edit
- Modify the value
- Press `Enter` to save

### 5. Delete a Secret

- Navigate to a secret
- Press `d` to delete
- Confirm with `y` or cancel with `n`

### 6. Quit

- Press `q` from the main browser view

## Running Tests

```bash
cargo test
```

## Troubleshooting

### "No credentials found"
Ensure your AWS credentials are configured. Run `aws sts get-caller-identity` to verify.

### "Access denied"
Your AWS credentials need `secretsmanager:ListSecrets`, `secretsmanager:GetSecretValue`, `secretsmanager:CreateSecret`, `secretsmanager:UpdateSecret`, and `secretsmanager:DeleteSecret` permissions.

### "Region not set"
Set `AWS_REGION` environment variable or configure via AWS CLI.
