function varargout = euler(varargin)
% EULER Call the C euler function.
% Usage: out = ricemath.dimensional.euler(dp, rho, v)
% Inputs: coherent SI units for physical values; exact structs use C field names.
% Output: numeric, text or struct; caller buffers are columns in C row order.
% Errors: ricemath:dimensional:<kind>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_dimensional_call('euler', varargin{:});
end
