# Deployment

## Building for Production

```sh
cargo build --release
```

The release binary is at `target/release/ge-healthcare-muse-cli`.

## Running in Production

```sh
# Start with default settings
./target/release/ge-healthcare-muse-cli start

# Override port and host via environment
PORT=8080 HOST=https://myapp.example.com ./target/release/ge-healthcare-muse-cli start
```

## Environment Variables

| Variable | Description | Default |
|----------|-------------|---------|
| `PORT` | Server port | 5150 |
| `HOST` | Public host URL | `http://localhost` |

## Containerization

### Podman / Docker

```dockerfile
FROM rust:1-bookworm AS builder
WORKDIR /app
COPY . .
RUN cargo build --release

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y ca-certificates && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY --from=builder /app/target/release/ge-healthcare-muse-cli .
COPY --from=builder /app/config ./config
COPY --from=builder /app/assets ./assets
EXPOSE 5150
CMD ["./ge-healthcare-muse-cli", "start"]
```

Build and run:

```sh
# Podman
podman build -t ge-muse-web .
podman run -p 5150:5150 ge-muse-web

# Docker
docker build -t ge-muse-web .
docker run -p 5150:5150 ge-muse-web
```

### Kubernetes (Civo)

Example deployment manifest:

```yaml
apiVersion: apps/v1
kind: Deployment
metadata:
  name: ge-muse-web
spec:
  replicas: 2
  selector:
    matchLabels:
      app: ge-muse-web
  template:
    metadata:
      labels:
        app: ge-muse-web
    spec:
      containers:
        - name: ge-muse-web
          image: registry.example.com/ge-muse-web:latest
          ports:
            - containerPort: 5150
          env:
            - name: HOST
              value: "https://ge-muse.example.com"
          resources:
            requests:
              memory: "64Mi"
              cpu: "100m"
            limits:
              memory: "256Mi"
              cpu: "500m"
---
apiVersion: v1
kind: Service
metadata:
  name: ge-muse-web
spec:
  selector:
    app: ge-muse-web
  ports:
    - port: 80
      targetPort: 5150
  type: ClusterIP
```

## Health Checks

Loco provides a default `/_health` endpoint that returns `200 OK` when the server is running. Use this for Kubernetes liveness and readiness probes:

```yaml
livenessProbe:
  httpGet:
    path: /_health
    port: 5150
  initialDelaySeconds: 5
  periodSeconds: 10
readinessProbe:
  httpGet:
    path: /_health
    port: 5150
  initialDelaySeconds: 3
  periodSeconds: 5
```

## Notes

- The application is **stateless** — no database, no persistent storage needed
- File uploads are processed in-memory (max 10 MB per file)
- Static assets (CSS) are bundled with the binary and served from `assets/static/`
- HTMX and Alpine.js are loaded from CDN — the container needs outbound internet access, or bundle them locally for air-gapped environments
