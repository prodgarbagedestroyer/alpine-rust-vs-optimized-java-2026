package com.example.orders.model;

public record StatsResponse(
    long totalOrders,
    double avgProcessingMs,
    long uptimeSeconds
) {}
