# The jyotish-rs web API. Build: docker build -t jyotish-api .
# Run:   docker run -p 8080:8080 jyotish-api   (then GET http://localhost:8080/v1/health)
# Settings are environment variables; see docs/API.md.

FROM rust:1.96-slim-bookworm AS build
# The Swiss Ephemeris is C code compiled by the sweph-sys crate.
RUN apt-get update && apt-get install -y --no-install-recommends build-essential && rm -rf /var/lib/apt/lists/*
WORKDIR /src
COPY . .
RUN cargo build --release --locked -p jyotish-api

FROM debian:bookworm-slim
RUN useradd --system --no-create-home jyotish && mkdir /data && chown jyotish /data
COPY --from=build /src/target/release/jyotish-api /usr/local/bin/jyotish-api
COPY desktop/src-tauri/ephe /app/ephe
# Keys are off unless JYOTISH_REQUIRE_KEYS=true; their database lives on the /data volume.
ENV JYOTISH_EPHE_PATH=/app/ephe PORT=8080 JYOTISH_DB=/data/jyotish-api.db
VOLUME /data
EXPOSE 8080
# Start as root only to hand the data volume to the service user (hosts such
# as Fly.io mount volumes owned by root), then drop to that user.
CMD ["sh", "-c", "chown jyotish /data && exec setpriv --reuid=jyotish --regid=jyotish --init-groups jyotish-api"]
