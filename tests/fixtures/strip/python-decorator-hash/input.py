@mark.case("sign", ["#", "a#b"])  # drop me
@mark.case('# not a comment')
def check(sign):
    return sign
