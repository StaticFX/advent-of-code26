#!/usr/bin/env kotlin

import java.io.File

val total = File("input.txt").readLines()
    .map(String::trim)
    .filter(String::isNotEmpty)
    .sumOf(::minSequence)

println(total)

fun minSequence(input: String): Int {
    val colorIndexes = input.indices.filter { input[it] != '?' }

    return (1..input.length).first { index ->
        colorIndexes
            .groupBy { it % index }
            .values
            .all {
                it.map { input[it] }
                    .distinct()
                    .size <= 1
            }
    }
}
