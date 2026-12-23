# Un seul Dockerfile pour tous les services : l'argument SERVICE choisit lequel.
FROM rust:1.97-slim-bookworm AS build
ARG SERVICE
WORKDIR /app
COPY . .
RUN cargo build --release --locked -p ${SERVICE}

FROM debian:bookworm-slim
ARG SERVICE
COPY --from=build /app/target/release/${SERVICE} /usr/local/bin/service
USER nobody
CMD ["service"]
