// name, size, alignment, smallest, biggest. Java tells the size of numbers and
// char only; the rest is up to the virtual machine.
void main() {
    show("byte", Byte.BYTES, Byte.MIN_VALUE, Byte.MAX_VALUE);
    show("short", Short.BYTES, Short.MIN_VALUE, Short.MAX_VALUE);
    show("int", Integer.BYTES, Integer.MIN_VALUE, Integer.MAX_VALUE);
    show("long", Long.BYTES, Long.MIN_VALUE, Long.MAX_VALUE);
    show("float", Float.BYTES, "", Float.MAX_VALUE);
    show("double", Double.BYTES, "", Double.MAX_VALUE);
    show("char", Character.BYTES, (int) Character.MIN_VALUE, (int) Character.MAX_VALUE);
}

void show(String name, int size, Object min, Object max) {
    IO.println(name + "|" + size + "||" + min + "|" + max);
}
