#' Add two numbers
#'
#' Adds `x` and `y` together and returns the result.
#'
#' @param x A number. The first summand.
#' @param y A number. The second summand.
#'
#' @returns A number: the sum of `x` and `y`.
#'
#' @details
#' This is a simple addition function. It works on scalars and vectors.
#'
#' @seealso [multiply()] for multiplication.
#'
#' @examples
#' add(1, 2)
#' add(10, 20)
#' add(c(1, 2), c(3, 4))
#'
#' @export
add <- function(x, y) {
  x + y
}
