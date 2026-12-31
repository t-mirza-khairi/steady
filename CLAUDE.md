# Branches

Create every new branch from the remote `main`, never from local `main` or another branch, and name it `feat/<short-kebab-case-name>`:

```bash
git fetch origin main
git switch --no-track -c feat/<name> origin/main
```
