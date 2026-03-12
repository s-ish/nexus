# Deployment & Production Setup

## Quick Start (Development)

```bash
# 1. Install dependencies
npm install

# 2. Build Rust WASM (optional, for full performance)
# Requires Rust and wasm-pack
npm run build:wasm

# 3. Start development server
npm run dev

# 4. Open http://localhost:3000
```

## Production Build

```bash
# Build everything (WASM + frontend)
./build-all.sh

# Or manually:
npm run build:wasm  # Build Rust → WASM
npm run build       # Build frontend (Vite)
```

## Deploy to Vercel

1. Push to GitHub
2. Import repository in Vercel
3. Set build command: `npm run build`
4. Set output directory: `apps/playground/dist`
5. Deploy

### Vercel Configuration

`vercel.json`:
```json
{
  "builds": [
    {
      "src": "apps/playground/package.json",
      "use": "@vercel/static-build",
      "config": {
        "distDir": "dist"
      }
    }
  ],
  "routes": [
    {
      "src": "/(.*)",
      "dest": "/apps/playground/index.html"
    }
  ]
}
```

## Deploy to Netlify

1. Add `netlify.toml`:
```toml
[build]
  publish = "apps/playground/dist/"
  command = "npm run build"

[build.environment]
  NODE_VERSION = "18"

[[redirects]]
  from = "/*"
  to = "/index.html"
  status = 200
```

2. Push to GitHub and connect Netlify

## Deploy to GitHub Pages

```bash
# Build with correct base
npm run build -- --base /nexus/

# Copy to docs folder
cp -r apps/playground/dist/* docs/

# Push to gh-pages branch
git checkout --orphan gh-pages
git add docs/
git commit -m "Deploy to GitHub Pages"
git push origin gh-pages --force
```

In repo settings, set GitHub Pages source to `gh-pages` branch.

## Self-hosted (Docker)

Create `Dockerfile`:

```dockerfile
FROM node:18-alpine AS builder

WORKDIR /app
COPY . .
RUN npm ci
RUN npm run build

FROM nginx:alpine
COPY --from=builder /app/apps/playground/dist /usr/share/nginx/html
COPY nginx.conf /etc/nginx/conf.d/default.conf

EXPOSE 80
CMD ["nginx", "-g", "daemon off;"]
```

`nginx.conf`:
```nginx
server {
    listen 80;
    root /usr/share/nginx/html;
    index index.html;

    location / {
        try_files $uri $uri/ /index.html;
    }

    # WASM MIME types
    location ~ \.wasm$ {
        add_header Content-Type application/wasm;
    }
}
```

Build and run:
```bash
docker build -t nexus .
docker run -p 8080:80 nexus
```

## Environment Variables

Create `.env` in `apps/playground/`:

```env
# Simulation settings
VITE_SIMULATION_SPEED=1.0
VITE_NODE_COUNT=10

# Analytics (optional)
VITE_GA_ID=G-XXXXXXXXXX
```

## Performance Optimizations

### CDN
- Use Cloudflare or Fastly for static assets
- Cache `.wasm` files with long TTL (they're hash-named)

### Compression
- Enable gzip/brotli for JS/CSS
- WASM is already compressed (gzip ~70% smaller)

### HTTP/2
- Enable HTTP/2 for multiplexing
- Critical for loading multiple WASM modules

### Caching Strategy
```
/*.html      - no-cache (always latest)
/*.js        - cache 1 hour
/*.css       - cache 1 hour
/*.wasm      - cache 1 year (immutable)
/assets/*    - cache 1 month
```

## Monitoring

### Error Tracking
- Sentry or LogRocket for frontend errors
- Monitor WASM initialization failures

### Analytics
- Track scenario launches
- Measure simulation performance
- User engagement metrics

### Performance
- Core Web Vitals (LCP, FID, CLS)
- First WASM module load time
- Time to first simulation tick

## Troubleshooting

### WASM Not Loading
- Check MIME type: `application/wasm` required
- Verify file exists in `public/nexus-wasm/`
- Check browser console for CORS errors

### Build Fails
- Ensure Rust toolchain: `rustup show`
- Install wasm target: `rustup target add wasm32-unknown-unknown`
- Install wasm-pack: `cargo install wasm-pack`

### Slow Performance
- Reduce node count in visualization
- Disable 3D view (WebGL intensive)
- Check for memory leaks in D3 updates

### Deployment 404s
- Ensure all routes redirect to `index.html`
- Check that `base` in Vite config is correct
- Verify Netlify/Vercel rewrite rules

---

For questions, see [FAQ](../README.md#faq) or open an issue.
