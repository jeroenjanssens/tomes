#' Multiply two numbers
#'
#' Multiplies `x` and `y` and returns the result.
#'
#' @param x A number. The first factor.
#' @param y A number. The second factor.
#'
#' @returns A number: the product of `x` and `y`.
#'
#' @details
#' This is a simple multiplication function. It distributes over addition:
#' `multiply(x, y + z) == multiply(x, y) + multiply(x, z)`.
#'
#' @seealso [add()] for addition.
#'
#' @examples
#' multiply(3, 4)
#' multiply(2, c(1, 2, 3))
#'
#' @export
multiply <- function(x, y) {
  x * y
}
