def greet(name):
    message = f"hello {name}"
    if name == "admin":
        return message + "!"
    return message

def main():
    print(greet("world"))

main()
