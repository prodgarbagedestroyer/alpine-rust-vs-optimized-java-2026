FROM maven:3.9-eclipse-temurin-25 AS builder

WORKDIR /app
COPY pom.xml .
COPY src ./src

RUN mvn clean package -DskipTests

FROM ghcr.io/graalvm/jdk:25-ol9

WORKDIR /app
COPY --from=builder /app/target/order-service-1.0.0.jar /app/order-service.jar
COPY --from=builder /app/target/lib /app/lib

ENV PORT=3000
EXPOSE 3000

ENTRYPOINT ["java", \
    "-XX:+UseG1GC", \
    "-XX:MaxGCPauseMillis=50", \
    "-XX:InitiatingHeapOccupancyPercent=35", \
    "-XX:G1NewSizePercent=20", \
    "-XX:G1MaxNewSizePercent=40", \
    "-cp", "/app/order-service.jar:/app/lib/*", \
    "com.example.orders.Main"]
