FROM rust:slim AS build
WORKDIR /src
COPY . .
RUN cargo build --release && cp target/release/{{ project_name }} /server

FROM debian:stable-slim
COPY --from=build /server /usr/local/bin/server
USER 65532:65532
ENV LISTEN_ADDR=0.0.0.0:3000
EXPOSE 3000
ENTRYPOINT ["/usr/local/bin/server"]
